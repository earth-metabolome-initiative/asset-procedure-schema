-- Migration: 006-photograph-procedures
-- Purpose: Typed photograph slots and execution records.
-- APS placement
-- `resources` of kind `'ownable'`
-- +-- procedure_templates -- photograph_procedure_templates
-- +-- procedures -- photograph_procedures
-- Slot | Role | Meaning
-- `photographed_with` | `instrument` | The camera takes the photograph.
-- `photographed_asset` | `input` | The subject survives photography, when the template names one.
-- `photograph` | `produced` | The procedure creates the photograph.

CREATE TABLE photograph_procedure_templates (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    FOREIGN KEY (namespace_id, id) REFERENCES procedure_templates (namespace_id, id) ON DELETE CASCADE,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    photographed_with_slot_namespace_id UUID NOT NULL,
    photographed_with_slot_id UUID NOT NULL,
    photographed_with_model_namespace_id UUID NOT NULL,
    photographed_with_model_id UUID NOT NULL,
    photographed_with_model_organization_namespace_id UUID NOT NULL,
    photographed_with_model_organization_id UUID NOT NULL,
    FOREIGN KEY (photographed_with_model_namespace_id, photographed_with_model_id, photographed_with_model_organization_namespace_id, photographed_with_model_organization_id) REFERENCES camera_models (namespace_id, id, organization_namespace_id, organization_id),
    photographed_with_slot_role_id TEXT GENERATED ALWAYS AS ('instrument') STORED NOT NULL,
    photographed_asset_slot_namespace_id UUID,
    photographed_asset_slot_id UUID,
    photographed_asset_model_namespace_id UUID,
    photographed_asset_model_id UUID,
    photographed_asset_model_organization_namespace_id UUID,
    photographed_asset_model_organization_id UUID,
    CHECK ((photographed_asset_model_organization_namespace_id IS NULL) = (photographed_asset_model_id IS NULL)),
    CHECK ((photographed_asset_model_organization_id IS NULL) = (photographed_asset_model_id IS NULL)),
    CHECK ((photographed_asset_slot_id IS NULL) = (photographed_asset_slot_namespace_id IS NULL)
        AND (photographed_asset_slot_id IS NULL) = (photographed_asset_model_namespace_id IS NULL)
        AND (photographed_asset_slot_id IS NULL) = (photographed_asset_model_id IS NULL)),
    FOREIGN KEY (photographed_asset_model_namespace_id, photographed_asset_model_id, photographed_asset_model_organization_namespace_id, photographed_asset_model_organization_id) REFERENCES physical_asset_models (namespace_id, id, organization_namespace_id, organization_id),
    photographed_asset_slot_role_id TEXT GENERATED ALWAYS AS (CASE WHEN photographed_asset_slot_id IS NOT NULL THEN 'input' END) STORED,
    photograph_slot_namespace_id UUID NOT NULL,
    photograph_slot_id UUID NOT NULL,
    photograph_model_namespace_id UUID NOT NULL,
    photograph_model_id UUID NOT NULL,
    photograph_model_organization_namespace_id UUID NOT NULL,
    photograph_model_organization_id UUID NOT NULL,
    FOREIGN KEY (photograph_model_namespace_id, photograph_model_id, photograph_model_organization_namespace_id, photograph_model_organization_id) REFERENCES photograph_models (namespace_id, id, organization_namespace_id, organization_id),
    photograph_slot_role_id TEXT GENERATED ALWAYS AS ('produced') STORED NOT NULL,
    FOREIGN KEY (photographed_with_slot_namespace_id, photographed_with_slot_id, namespace_id, id, photographed_with_model_namespace_id, photographed_with_model_id, photographed_with_slot_role_id, organization_namespace_id, organization_id)
        REFERENCES procedure_template_slots (namespace_id, id, procedure_template_namespace_id, procedure_template_id, asset_model_namespace_id, asset_model_id, role_id, organization_namespace_id, organization_id) ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (photographed_asset_slot_namespace_id, photographed_asset_slot_id, namespace_id, id, photographed_asset_model_namespace_id, photographed_asset_model_id, photographed_asset_slot_role_id, organization_namespace_id, organization_id)
        REFERENCES procedure_template_slots (namespace_id, id, procedure_template_namespace_id, procedure_template_id, asset_model_namespace_id, asset_model_id, role_id, organization_namespace_id, organization_id) ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (photograph_slot_namespace_id, photograph_slot_id, namespace_id, id, photograph_model_namespace_id, photograph_model_id, photograph_slot_role_id, organization_namespace_id, organization_id)
        REFERENCES procedure_template_slots (namespace_id, id, procedure_template_namespace_id, procedure_template_id, asset_model_namespace_id, asset_model_id, role_id, organization_namespace_id, organization_id) ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED,
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    photographed_with_model_archived BOOLEAN NOT NULL DEFAULT FALSE,
    photographed_asset_model_archived BOOLEAN NOT NULL DEFAULT FALSE,
    photograph_model_archived BOOLEAN NOT NULL DEFAULT FALSE,
    UNIQUE (namespace_id, id, organization_namespace_id, organization_id),
    UNIQUE (namespace_id, id, archived, organization_namespace_id, organization_id),
    FOREIGN KEY (photographed_with_model_namespace_id, photographed_with_model_id, photographed_with_model_archived, photographed_with_model_organization_namespace_id, photographed_with_model_organization_id) REFERENCES camera_models (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (photographed_asset_model_namespace_id, photographed_asset_model_id, photographed_asset_model_archived, photographed_asset_model_organization_namespace_id, photographed_asset_model_organization_id) REFERENCES physical_asset_models (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (photograph_model_namespace_id, photograph_model_id, photograph_model_archived, photograph_model_organization_namespace_id, photograph_model_organization_id) REFERENCES photograph_models (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (organization_namespace_id, organization_id, namespace_id, id, archived) REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE photograph_procedure_templates IS 'Typed slots and parameters for photograph.';
COMMENT ON COLUMN photograph_procedure_templates.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN photograph_procedure_templates.id IS 'Identity shared with the parent template.';
COMMENT ON COLUMN photograph_procedure_templates.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN photograph_procedure_templates.organization_id IS 'Organization containing the parent resource.';
COMMENT ON COLUMN photograph_procedure_templates.photographed_with_slot_namespace_id IS 'Namespace of `photographed_with_slot_id`.';
COMMENT ON COLUMN photograph_procedure_templates.photographed_with_slot_id IS 'Slot declaring the `photographed_with` assets.';
COMMENT ON COLUMN photograph_procedure_templates.photographed_with_model_namespace_id IS 'Namespace of `photographed_with_model_id`.';
COMMENT ON COLUMN photograph_procedure_templates.photographed_with_model_id IS 'Admissible model for the `photographed_with` slot.';
COMMENT ON COLUMN photograph_procedure_templates.photographed_with_model_organization_namespace_id IS 'Namespace of `photographed_with_model_organization_id`.';
COMMENT ON COLUMN photograph_procedure_templates.photographed_with_model_organization_id IS 'connetto organization owning the row named by `photographed_with_model_id`.';
COMMENT ON COLUMN photograph_procedure_templates.photographed_with_slot_role_id IS 'Required role of the `photographed_with` slot.';
COMMENT ON COLUMN photograph_procedure_templates.photographed_asset_slot_namespace_id IS 'Namespace of `photographed_asset_slot_id`.';
COMMENT ON COLUMN photograph_procedure_templates.photographed_asset_slot_id IS 'Slot declaring the `photographed_asset` assets, absent when the photograph shows no asset, such as an overview of a site.';
COMMENT ON COLUMN photograph_procedure_templates.photographed_asset_model_namespace_id IS 'Namespace of `photographed_asset_model_id`.';
COMMENT ON COLUMN photograph_procedure_templates.photographed_asset_model_id IS 'Admissible model for the `photographed_asset` slot.';
COMMENT ON COLUMN photograph_procedure_templates.photographed_asset_model_organization_namespace_id IS 'Namespace of `photographed_asset_model_organization_id`.';
COMMENT ON COLUMN photograph_procedure_templates.photographed_asset_model_organization_id IS 'connetto organization owning the row named by `photographed_asset_model_id`.';
COMMENT ON COLUMN photograph_procedure_templates.photographed_asset_slot_role_id IS 'Required role of the `photographed_asset` slot, absent with the slot.';
COMMENT ON COLUMN photograph_procedure_templates.photograph_slot_namespace_id IS 'Namespace of `photograph_slot_id`.';
COMMENT ON COLUMN photograph_procedure_templates.photograph_slot_id IS 'Slot declaring the `photograph` assets.';
COMMENT ON COLUMN photograph_procedure_templates.photograph_model_namespace_id IS 'Namespace of `photograph_model_id`.';
COMMENT ON COLUMN photograph_procedure_templates.photograph_model_id IS 'Admissible model for the `photograph` slot.';
COMMENT ON COLUMN photograph_procedure_templates.photograph_model_organization_namespace_id IS 'Namespace of `photograph_model_organization_id`.';
COMMENT ON COLUMN photograph_procedure_templates.photograph_model_organization_id IS 'connetto organization owning the row named by `photograph_model_id`.';
COMMENT ON COLUMN photograph_procedure_templates.photograph_slot_role_id IS 'Required role of the `photograph` slot.';
COMMENT ON COLUMN photograph_procedure_templates.archived IS 'Archive state inherited from this resource.';
COMMENT ON COLUMN photograph_procedure_templates.photographed_with_model_archived IS 'Archive state of the row named by `photographed_with_model_id`.';
COMMENT ON COLUMN photograph_procedure_templates.photographed_asset_model_archived IS 'Archive state of the row named by `photographed_asset_model_id`.';
COMMENT ON COLUMN photograph_procedure_templates.photograph_model_archived IS 'Archive state of the row named by `photograph_model_id`.';
-- Supports lookups by `photograph_model_id` and the foreign key check from `photograph_models`.
CREATE INDEX ON photograph_procedure_templates (photograph_model_namespace_id, photograph_model_id);
-- Supports lookups by `photographed_asset_model_id` and the foreign key check from `physical_asset_models`.
CREATE INDEX ON photograph_procedure_templates (photographed_asset_model_namespace_id, photographed_asset_model_id);
-- Supports lookups by `photographed_with_model_id` and the foreign key check from `camera_models`.
CREATE INDEX ON photograph_procedure_templates (photographed_with_model_namespace_id, photographed_with_model_id);
INSERT INTO table_names (id) VALUES ('photograph_procedure_templates');
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'photograph_procedure_templates'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id = 'procedure_templates'
    UNION SELECT 'photograph_procedure_templates', 'photograph_procedure_templates';
-- Rejects a `photograph_procedure_templates` row off the path of its template's `table_name_id` or of a template that is not a draft.
CREATE TRIGGER photograph_procedure_templates_guard AFTER INSERT ON photograph_procedure_templates
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_template_subtype();
-- Rejects a changed `photograph_procedure_templates` row of a template that is not a draft.
CREATE TRIGGER photograph_procedure_templates_guard_update AFTER UPDATE OF namespace_id, id, photographed_with_slot_namespace_id, photographed_with_slot_id, photographed_with_model_namespace_id, photographed_with_model_id, photographed_with_slot_role_id, photographed_asset_slot_namespace_id, photographed_asset_slot_id, photographed_asset_model_namespace_id, photographed_asset_model_id, photographed_asset_slot_role_id, photograph_slot_namespace_id, photograph_slot_id, photograph_model_namespace_id, photograph_model_id, photograph_slot_role_id ON photograph_procedure_templates
    FOR EACH ROW WHEN (OLD.namespace_id IS DISTINCT FROM NEW.namespace_id
        OR OLD.id IS DISTINCT FROM NEW.id
        OR OLD.photographed_with_slot_namespace_id IS DISTINCT FROM NEW.photographed_with_slot_namespace_id
        OR OLD.photographed_with_slot_id IS DISTINCT FROM NEW.photographed_with_slot_id
        OR OLD.photographed_with_model_namespace_id IS DISTINCT FROM NEW.photographed_with_model_namespace_id
        OR OLD.photographed_with_model_id IS DISTINCT FROM NEW.photographed_with_model_id
        OR OLD.photographed_with_slot_role_id IS DISTINCT FROM NEW.photographed_with_slot_role_id
        OR OLD.photographed_asset_slot_namespace_id IS DISTINCT FROM NEW.photographed_asset_slot_namespace_id
        OR OLD.photographed_asset_slot_id IS DISTINCT FROM NEW.photographed_asset_slot_id
        OR OLD.photographed_asset_model_namespace_id IS DISTINCT FROM NEW.photographed_asset_model_namespace_id
        OR OLD.photographed_asset_model_id IS DISTINCT FROM NEW.photographed_asset_model_id
        OR OLD.photographed_asset_slot_role_id IS DISTINCT FROM NEW.photographed_asset_slot_role_id
        OR OLD.photograph_slot_namespace_id IS DISTINCT FROM NEW.photograph_slot_namespace_id
        OR OLD.photograph_slot_id IS DISTINCT FROM NEW.photograph_slot_id
        OR OLD.photograph_model_namespace_id IS DISTINCT FROM NEW.photograph_model_namespace_id
        OR OLD.photograph_model_id IS DISTINCT FROM NEW.photograph_model_id
        OR OLD.photograph_slot_role_id IS DISTINCT FROM NEW.photograph_slot_role_id) EXECUTE FUNCTION guard_procedure_template_subtype();
-- Rejects deleting the `photograph_procedure_templates` row of a template that is not a draft.
CREATE TRIGGER photograph_procedure_templates_delete_guard BEFORE DELETE ON photograph_procedure_templates
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_template_subtype();

-- Rejects at commit a template without the `photograph_procedure_templates` row its table requires.
CREATE FUNCTION require_photograph_procedure_templates_row() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    row_namespace_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.namespace_id ELSE NEW.namespace_id END;
    row_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.id ELSE NEW.id END;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.procedure_templates root
        JOIN public.table_name_ancestors path ON path.descendant_table_name_id = root.table_name_id
        WHERE root.namespace_id = row_namespace_id AND root.id = row_id AND path.ancestor_table_name_id = 'photograph_procedure_templates'::public.table_kind
    ) AND NOT EXISTS (SELECT 1 FROM public.photograph_procedure_templates row WHERE row.namespace_id = row_namespace_id AND row.id = row_id) THEN
        RAISE EXCEPTION '% names a table extending % but has no row there', row_id, 'photograph_procedure_templates'
            USING ERRCODE = 'foreign_key_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_photograph_procedure_templates_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_photograph_procedure_templates_row() FROM PUBLIC;
-- Requires the `photograph_procedure_templates` row of a template inserted with that table name.
CREATE CONSTRAINT TRIGGER photograph_procedure_templates_row AFTER INSERT ON procedure_templates
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'photograph_procedure_templates')
    EXECUTE FUNCTION require_photograph_procedure_templates_row();
-- Keeps a template from losing its `photograph_procedure_templates` row.
CREATE CONSTRAINT TRIGGER photograph_procedure_templates_kept AFTER DELETE ON photograph_procedure_templates
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_photograph_procedure_templates_row();

REVOKE ALL ON photograph_procedure_templates FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT, INSERT ON photograph_procedure_templates TO authenticated, bot_installation, delegated;
ALTER TABLE photograph_procedure_templates ENABLE ROW LEVEL SECURITY;
ALTER TABLE photograph_procedure_templates FORCE ROW LEVEL SECURITY;
CREATE POLICY photograph_procedure_templates_select ON photograph_procedure_templates FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY photograph_procedure_templates_insert ON photograph_procedure_templates FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace()) AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND ((photographed_with_model_organization_namespace_id, photographed_with_model_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (photographed_with_model_namespace_id, photographed_with_model_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE)))
        AND (photographed_asset_model_id IS NULL OR ((photographed_asset_model_organization_namespace_id, photographed_asset_model_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (photographed_asset_model_namespace_id, photographed_asset_model_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))))
        AND ((photograph_model_organization_namespace_id, photograph_model_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (photograph_model_namespace_id, photograph_model_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY photograph_procedure_templates_archived_insert ON photograph_procedure_templates AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived AND NOT photographed_with_model_archived AND NOT photographed_asset_model_archived AND NOT photograph_model_archived);
CREATE POLICY photograph_procedure_templates_blocked_select ON photograph_procedure_templates AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY photograph_procedure_templates_blocked_insert ON photograph_procedure_templates AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

CREATE TABLE photograph_procedures (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    FOREIGN KEY (namespace_id, id) REFERENCES procedures (namespace_id, id) ON DELETE CASCADE,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    photograph_procedure_template_namespace_id UUID NOT NULL,
    photograph_procedure_template_id UUID NOT NULL,
    photograph_procedure_template_organization_namespace_id UUID NOT NULL,
    photograph_procedure_template_organization_id UUID NOT NULL,
    FOREIGN KEY (photograph_procedure_template_namespace_id, photograph_procedure_template_id, photograph_procedure_template_organization_namespace_id, photograph_procedure_template_organization_id) REFERENCES photograph_procedure_templates (namespace_id, id, organization_namespace_id, organization_id),
    status_id TEXT NOT NULL DEFAULT 'planned',
    FOREIGN KEY (namespace_id, id, photograph_procedure_template_namespace_id, photograph_procedure_template_id, status_id, organization_namespace_id, organization_id)
        REFERENCES procedures (namespace_id, id, procedure_template_namespace_id, procedure_template_id, status_id, organization_namespace_id, organization_id) ON DELETE CASCADE
        DEFERRABLE INITIALLY DEFERRED,
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    photograph_procedure_template_archived BOOLEAN NOT NULL DEFAULT FALSE,
    FOREIGN KEY (photograph_procedure_template_namespace_id, photograph_procedure_template_id, photograph_procedure_template_archived, photograph_procedure_template_organization_namespace_id, photograph_procedure_template_organization_id) REFERENCES photograph_procedure_templates (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (organization_namespace_id, organization_id, namespace_id, id, archived) REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE photograph_procedures IS 'Recorded execution of a photograph template.';
COMMENT ON COLUMN photograph_procedures.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN photograph_procedures.id IS 'Identity shared with the parent procedure.';
COMMENT ON COLUMN photograph_procedures.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN photograph_procedures.organization_id IS 'Organization containing the parent resource.';
COMMENT ON COLUMN photograph_procedures.photograph_procedure_template_namespace_id IS 'Namespace of `photograph_procedure_template_id`.';
COMMENT ON COLUMN photograph_procedures.photograph_procedure_template_id IS 'Typed template executed by this procedure.';
COMMENT ON COLUMN photograph_procedures.photograph_procedure_template_organization_namespace_id IS 'Namespace of `photograph_procedure_template_organization_id`.';
COMMENT ON COLUMN photograph_procedures.photograph_procedure_template_organization_id IS 'connetto organization owning the row named by `photograph_procedure_template_id`.';
COMMENT ON COLUMN photograph_procedures.status_id IS 'Execution status copied from the parent procedure.';
COMMENT ON COLUMN photograph_procedures.archived IS 'Archive state inherited from this resource.';
COMMENT ON COLUMN photograph_procedures.photograph_procedure_template_archived IS 'Archive state of the row named by `photograph_procedure_template_id`.';
-- Supports lookups by `photograph_procedure_template_id` and the foreign key check from `photograph_procedure_templates`.
CREATE INDEX ON photograph_procedures (photograph_procedure_template_namespace_id, photograph_procedure_template_id);
INSERT INTO table_names (id) VALUES ('photograph_procedures');
UPDATE table_names SET instance_table_name_id = 'photograph_procedures'
    WHERE id = 'photograph_procedure_templates';
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'photograph_procedures'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id = 'procedures'
    UNION SELECT 'photograph_procedures', 'photograph_procedures';
-- Rejects a `photograph_procedures` row off the path of its procedure's `table_name_id` or inserted closed.
CREATE TRIGGER photograph_procedures_guard AFTER INSERT ON photograph_procedures
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_subtype();
-- Rejects a changed `photograph_procedures` row of a closed procedure.
CREATE TRIGGER photograph_procedures_guard_update AFTER UPDATE OF namespace_id, id, photograph_procedure_template_namespace_id, photograph_procedure_template_id, status_id ON photograph_procedures
    FOR EACH ROW WHEN (OLD.namespace_id IS DISTINCT FROM NEW.namespace_id
        OR OLD.id IS DISTINCT FROM NEW.id
        OR OLD.photograph_procedure_template_namespace_id IS DISTINCT FROM NEW.photograph_procedure_template_namespace_id
        OR OLD.photograph_procedure_template_id IS DISTINCT FROM NEW.photograph_procedure_template_id
        OR OLD.status_id IS DISTINCT FROM NEW.status_id) EXECUTE FUNCTION guard_procedure_subtype();
-- Rejects deleting the `photograph_procedures` row of a closed procedure that still exists.
CREATE TRIGGER photograph_procedures_delete_guard BEFORE DELETE ON photograph_procedures
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_subtype();

-- Writes a procedure's new status into its `photograph_procedures` row, whose deferred
-- foreign key holds it equal to the procedure at commit.
CREATE FUNCTION copy_photograph_procedures_status() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    UPDATE public.photograph_procedures SET status_id = NEW.status_id WHERE namespace_id = NEW.namespace_id AND id = NEW.id;
    RETURN NULL;
END;
$$;
REVOKE ALL ON photograph_procedures FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT UPDATE (status_id) ON photograph_procedures TO aps_writer;
ALTER FUNCTION copy_photograph_procedures_status() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION copy_photograph_procedures_status() FROM PUBLIC;
-- Copies a changed procedure status into its `photograph_procedures` row.
CREATE TRIGGER procedures_status_copy_photograph_procedures AFTER UPDATE OF status_id ON procedures
    FOR EACH ROW WHEN (OLD.status_id IS DISTINCT FROM NEW.status_id) EXECUTE FUNCTION copy_photograph_procedures_status();

-- Rejects at commit a procedure without the `photograph_procedures` row its table requires.
CREATE FUNCTION require_photograph_procedures_row() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    row_namespace_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.namespace_id ELSE NEW.namespace_id END;
    row_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.id ELSE NEW.id END;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.procedures root
        JOIN public.table_name_ancestors path ON path.descendant_table_name_id = root.table_name_id
        WHERE root.namespace_id = row_namespace_id AND root.id = row_id AND path.ancestor_table_name_id = 'photograph_procedures'::public.table_kind
    ) AND NOT EXISTS (SELECT 1 FROM public.photograph_procedures row WHERE row.namespace_id = row_namespace_id AND row.id = row_id) THEN
        RAISE EXCEPTION '% names a table extending % but has no row there', row_id, 'photograph_procedures'
            USING ERRCODE = 'foreign_key_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_photograph_procedures_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_photograph_procedures_row() FROM PUBLIC;
-- Requires the `photograph_procedures` row of a procedure inserted with that table name.
CREATE CONSTRAINT TRIGGER photograph_procedures_row AFTER INSERT ON procedures
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'photograph_procedures')
    EXECUTE FUNCTION require_photograph_procedures_row();
-- Keeps a procedure from losing its `photograph_procedures` row.
CREATE CONSTRAINT TRIGGER photograph_procedures_kept AFTER DELETE ON photograph_procedures
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_photograph_procedures_row();

-- Copies its procedure's status into a new `photograph_procedures` row.
CREATE FUNCTION initialize_photograph_procedures_status() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    parent_status TEXT;
BEGIN
    SELECT procedure.status_id INTO parent_status
    FROM public.procedures procedure
    WHERE procedure.namespace_id = NEW.namespace_id AND procedure.id = NEW.id
        AND procedure.procedure_template_namespace_id = NEW.photograph_procedure_template_namespace_id AND procedure.procedure_template_id = NEW.photograph_procedure_template_id
        AND procedure.organization_namespace_id = NEW.organization_namespace_id AND procedure.organization_id = NEW.organization_id;
    IF FOUND THEN
        NEW.status_id := parent_status;
    END IF;
    RETURN NEW;
END;
$$;
ALTER FUNCTION initialize_photograph_procedures_status() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION initialize_photograph_procedures_status() FROM PUBLIC;
-- Gives a new `photograph_procedures` row the status of its procedure.
CREATE TRIGGER photograph_procedures_status_initialize BEFORE INSERT ON photograph_procedures
    FOR EACH ROW EXECUTE FUNCTION initialize_photograph_procedures_status();

GRANT SELECT, INSERT (namespace_id, id, organization_namespace_id, organization_id, photograph_procedure_template_namespace_id, photograph_procedure_template_id, photograph_procedure_template_organization_namespace_id, photograph_procedure_template_organization_id, archived, photograph_procedure_template_archived) ON photograph_procedures TO authenticated, bot_installation, delegated;
ALTER TABLE photograph_procedures ENABLE ROW LEVEL SECURITY;
ALTER TABLE photograph_procedures FORCE ROW LEVEL SECURITY;
CREATE POLICY photograph_procedures_select ON photograph_procedures FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY photograph_procedures_insert ON photograph_procedures FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace()) AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))) AND ((photograph_procedure_template_organization_namespace_id, photograph_procedure_template_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (photograph_procedure_template_namespace_id, photograph_procedure_template_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY photograph_procedures_archived_insert ON photograph_procedures AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived AND NOT photograph_procedure_template_archived);
CREATE POLICY photograph_procedures_blocked_select ON photograph_procedures AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY photograph_procedures_blocked_insert ON photograph_procedures AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

-- Records every change in connetto's `audit_events`.
CREATE TRIGGER photograph_procedure_templates_audit AFTER INSERT OR DELETE ON photograph_procedure_templates
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `photograph_procedure_templates` row in connetto's `audit_events`.
CREATE TRIGGER photograph_procedure_templates_update_audit AFTER UPDATE ON photograph_procedure_templates
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every new or deleted `photograph_procedures` row in connetto's `audit_events`.
CREATE TRIGGER photograph_procedures_audit AFTER INSERT OR DELETE ON photograph_procedures
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `photograph_procedures` row in connetto's `audit_events`.
CREATE TRIGGER photograph_procedures_update_audit AFTER UPDATE ON photograph_procedures
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
