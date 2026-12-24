-- Migration: 009-freezing-procedures
-- Purpose: Typed freezing slots and execution records.
-- APS placement
-- `resources` of kind `'ownable'`
-- +-- procedure_templates -- freezing_procedure_templates
-- +-- procedures -- freezing_procedures
-- Slot | Role | Meaning
-- `frozen_with` | `instrument` | The freezer cools the container.
-- `frozen_container` | `input` | The container remains after freezing.

CREATE TABLE freezing_procedure_templates (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    FOREIGN KEY (namespace_id, id) REFERENCES procedure_templates (namespace_id, id) ON DELETE CASCADE,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    frozen_with_slot_namespace_id UUID NOT NULL,
    frozen_with_slot_id UUID NOT NULL,
    frozen_with_model_namespace_id UUID NOT NULL,
    frozen_with_model_id UUID NOT NULL,
    frozen_with_model_organization_namespace_id UUID NOT NULL,
    frozen_with_model_organization_id UUID NOT NULL,
    FOREIGN KEY (frozen_with_model_namespace_id, frozen_with_model_id, frozen_with_model_organization_namespace_id, frozen_with_model_organization_id) REFERENCES freezer_models (namespace_id, id, organization_namespace_id, organization_id),
    frozen_with_slot_role_id TEXT GENERATED ALWAYS AS ('instrument') STORED NOT NULL,
    frozen_container_slot_namespace_id UUID NOT NULL,
    frozen_container_slot_id UUID NOT NULL,
    frozen_container_model_namespace_id UUID NOT NULL,
    frozen_container_model_id UUID NOT NULL,
    frozen_container_model_organization_namespace_id UUID NOT NULL,
    frozen_container_model_organization_id UUID NOT NULL,
    FOREIGN KEY (frozen_container_model_namespace_id, frozen_container_model_id, frozen_container_model_organization_namespace_id, frozen_container_model_organization_id) REFERENCES volumetric_container_models (namespace_id, id, organization_namespace_id, organization_id),
    frozen_container_slot_role_id TEXT GENERATED ALWAYS AS ('input') STORED NOT NULL,
    temperature_k DOUBLE PRECISION NOT NULL DEFAULT 203.15 CHECK (temperature_k > 0.0 AND temperature_k < 'Infinity'::double precision),
    temperature_tolerance_percentage DOUBLE PRECISION NOT NULL DEFAULT 5.0 CHECK ( temperature_tolerance_percentage > 0.0 AND temperature_tolerance_percentage <= 100.0 ),
    duration_s DOUBLE PRECISION NOT NULL DEFAULT 43200.0 CHECK (duration_s > 1800.0 AND duration_s <= 604800.0),
    duration_tolerance_percentage DOUBLE PRECISION NOT NULL DEFAULT 5.0 CHECK (duration_tolerance_percentage > 0.0 AND duration_tolerance_percentage <= 100.0),
    FOREIGN KEY (frozen_with_slot_namespace_id, frozen_with_slot_id, namespace_id, id, frozen_with_model_namespace_id, frozen_with_model_id, frozen_with_slot_role_id, organization_namespace_id, organization_id)
        REFERENCES procedure_template_slots (namespace_id, id, procedure_template_namespace_id, procedure_template_id, asset_model_namespace_id, asset_model_id, role_id, organization_namespace_id, organization_id) ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (frozen_container_slot_namespace_id, frozen_container_slot_id, namespace_id, id, frozen_container_model_namespace_id, frozen_container_model_id, frozen_container_slot_role_id, organization_namespace_id, organization_id)
        REFERENCES procedure_template_slots (namespace_id, id, procedure_template_namespace_id, procedure_template_id, asset_model_namespace_id, asset_model_id, role_id, organization_namespace_id, organization_id) ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED,
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    frozen_with_model_archived BOOLEAN NOT NULL DEFAULT FALSE,
    frozen_container_model_archived BOOLEAN NOT NULL DEFAULT FALSE,
    UNIQUE (namespace_id, id, organization_namespace_id, organization_id),
    UNIQUE (namespace_id, id, archived, organization_namespace_id, organization_id),
    FOREIGN KEY (frozen_with_model_namespace_id, frozen_with_model_id, frozen_with_model_archived, frozen_with_model_organization_namespace_id, frozen_with_model_organization_id) REFERENCES freezer_models (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (frozen_container_model_namespace_id, frozen_container_model_id, frozen_container_model_archived, frozen_container_model_organization_namespace_id, frozen_container_model_organization_id) REFERENCES volumetric_container_models (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (organization_namespace_id, organization_id, namespace_id, id, archived) REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE freezing_procedure_templates IS 'Typed slots and parameters for freezing.';
COMMENT ON COLUMN freezing_procedure_templates.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN freezing_procedure_templates.id IS 'Identity shared with the parent template.';
COMMENT ON COLUMN freezing_procedure_templates.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN freezing_procedure_templates.organization_id IS 'Organization containing the parent resource.';
COMMENT ON COLUMN freezing_procedure_templates.frozen_with_slot_namespace_id IS 'Namespace of `frozen_with_slot_id`.';
COMMENT ON COLUMN freezing_procedure_templates.frozen_with_slot_id IS 'Slot declaring the `frozen_with` assets.';
COMMENT ON COLUMN freezing_procedure_templates.frozen_with_model_namespace_id IS 'Namespace of `frozen_with_model_id`.';
COMMENT ON COLUMN freezing_procedure_templates.frozen_with_model_id IS 'Admissible model for the `frozen_with` slot.';
COMMENT ON COLUMN freezing_procedure_templates.frozen_with_model_organization_namespace_id IS 'Namespace of `frozen_with_model_organization_id`.';
COMMENT ON COLUMN freezing_procedure_templates.frozen_with_model_organization_id IS 'connetto organization owning the row named by `frozen_with_model_id`.';
COMMENT ON COLUMN freezing_procedure_templates.frozen_with_slot_role_id IS 'Required role of the `frozen_with` slot.';
COMMENT ON COLUMN freezing_procedure_templates.frozen_container_slot_namespace_id IS 'Namespace of `frozen_container_slot_id`.';
COMMENT ON COLUMN freezing_procedure_templates.frozen_container_slot_id IS 'Slot declaring the `frozen_container` assets.';
COMMENT ON COLUMN freezing_procedure_templates.frozen_container_model_namespace_id IS 'Namespace of `frozen_container_model_id`.';
COMMENT ON COLUMN freezing_procedure_templates.frozen_container_model_id IS 'Admissible model for the `frozen_container` slot.';
COMMENT ON COLUMN freezing_procedure_templates.frozen_container_model_organization_namespace_id IS 'Namespace of `frozen_container_model_organization_id`.';
COMMENT ON COLUMN freezing_procedure_templates.frozen_container_model_organization_id IS 'connetto organization owning the row named by `frozen_container_model_id`.';
COMMENT ON COLUMN freezing_procedure_templates.frozen_container_slot_role_id IS 'Required role of the `frozen_container` slot.';
COMMENT ON COLUMN freezing_procedure_templates.temperature_k IS 'Target temperature in kelvin.';
COMMENT ON COLUMN freezing_procedure_templates.temperature_tolerance_percentage IS 'Allowed temperature deviation as a percentage of the target.';
COMMENT ON COLUMN freezing_procedure_templates.duration_s IS 'Treatment duration in seconds.';
COMMENT ON COLUMN freezing_procedure_templates.duration_tolerance_percentage IS 'Allowed duration deviation as a percentage of the target.';
COMMENT ON COLUMN freezing_procedure_templates.archived IS 'Archive state inherited from this resource.';
COMMENT ON COLUMN freezing_procedure_templates.frozen_with_model_archived IS 'Archive state of the row named by `frozen_with_model_id`.';
COMMENT ON COLUMN freezing_procedure_templates.frozen_container_model_archived IS 'Archive state of the row named by `frozen_container_model_id`.';
-- Supports lookups by `frozen_container_model_id` and the foreign key check from `volumetric_container_models`.
CREATE INDEX ON freezing_procedure_templates (frozen_container_model_namespace_id, frozen_container_model_id);
-- Supports lookups by `frozen_with_model_id` and the foreign key check from `freezer_models`.
CREATE INDEX ON freezing_procedure_templates (frozen_with_model_namespace_id, frozen_with_model_id);
INSERT INTO table_names (id) VALUES ('freezing_procedure_templates');
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'freezing_procedure_templates'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id = 'procedure_templates'
    UNION SELECT 'freezing_procedure_templates', 'freezing_procedure_templates';
-- Rejects a `freezing_procedure_templates` row off the path of its template's `table_name_id` or of a template that is not a draft.
CREATE TRIGGER freezing_procedure_templates_guard AFTER INSERT ON freezing_procedure_templates
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_template_subtype();
-- Rejects a changed `freezing_procedure_templates` row of a template that is not a draft.
CREATE TRIGGER freezing_procedure_templates_guard_update AFTER UPDATE OF namespace_id, id, frozen_with_slot_namespace_id, frozen_with_slot_id, frozen_with_model_namespace_id, frozen_with_model_id, frozen_with_slot_role_id, frozen_container_slot_namespace_id, frozen_container_slot_id, frozen_container_model_namespace_id, frozen_container_model_id, frozen_container_slot_role_id, temperature_k, temperature_tolerance_percentage, duration_s, duration_tolerance_percentage ON freezing_procedure_templates
    FOR EACH ROW WHEN (OLD.namespace_id IS DISTINCT FROM NEW.namespace_id
        OR OLD.id IS DISTINCT FROM NEW.id
        OR OLD.frozen_with_slot_namespace_id IS DISTINCT FROM NEW.frozen_with_slot_namespace_id
        OR OLD.frozen_with_slot_id IS DISTINCT FROM NEW.frozen_with_slot_id
        OR OLD.frozen_with_model_namespace_id IS DISTINCT FROM NEW.frozen_with_model_namespace_id
        OR OLD.frozen_with_model_id IS DISTINCT FROM NEW.frozen_with_model_id
        OR OLD.frozen_with_slot_role_id IS DISTINCT FROM NEW.frozen_with_slot_role_id
        OR OLD.frozen_container_slot_namespace_id IS DISTINCT FROM NEW.frozen_container_slot_namespace_id
        OR OLD.frozen_container_slot_id IS DISTINCT FROM NEW.frozen_container_slot_id
        OR OLD.frozen_container_model_namespace_id IS DISTINCT FROM NEW.frozen_container_model_namespace_id
        OR OLD.frozen_container_model_id IS DISTINCT FROM NEW.frozen_container_model_id
        OR OLD.frozen_container_slot_role_id IS DISTINCT FROM NEW.frozen_container_slot_role_id
        OR OLD.temperature_k IS DISTINCT FROM NEW.temperature_k
        OR OLD.temperature_tolerance_percentage IS DISTINCT FROM NEW.temperature_tolerance_percentage
        OR OLD.duration_s IS DISTINCT FROM NEW.duration_s
        OR OLD.duration_tolerance_percentage IS DISTINCT FROM NEW.duration_tolerance_percentage) EXECUTE FUNCTION guard_procedure_template_subtype();
-- Rejects deleting the `freezing_procedure_templates` row of a template that is not a draft.
CREATE TRIGGER freezing_procedure_templates_delete_guard BEFORE DELETE ON freezing_procedure_templates
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_template_subtype();

-- Rejects at commit a template without the `freezing_procedure_templates` row its table requires.
CREATE FUNCTION require_freezing_procedure_templates_row() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    row_namespace_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.namespace_id ELSE NEW.namespace_id END;
    row_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.id ELSE NEW.id END;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.procedure_templates root
        JOIN public.table_name_ancestors path ON path.descendant_table_name_id = root.table_name_id
        WHERE root.namespace_id = row_namespace_id AND root.id = row_id AND path.ancestor_table_name_id = 'freezing_procedure_templates'::public.table_kind
    ) AND NOT EXISTS (SELECT 1 FROM public.freezing_procedure_templates row WHERE row.namespace_id = row_namespace_id AND row.id = row_id) THEN
        RAISE EXCEPTION '% names a table extending % but has no row there', row_id, 'freezing_procedure_templates'
            USING ERRCODE = 'foreign_key_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_freezing_procedure_templates_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_freezing_procedure_templates_row() FROM PUBLIC;
-- Requires the `freezing_procedure_templates` row of a template inserted with that table name.
CREATE CONSTRAINT TRIGGER freezing_procedure_templates_row AFTER INSERT ON procedure_templates
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'freezing_procedure_templates')
    EXECUTE FUNCTION require_freezing_procedure_templates_row();
-- Keeps a template from losing its `freezing_procedure_templates` row.
CREATE CONSTRAINT TRIGGER freezing_procedure_templates_kept AFTER DELETE ON freezing_procedure_templates
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_freezing_procedure_templates_row();

REVOKE ALL ON freezing_procedure_templates FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT, INSERT, UPDATE (temperature_k, temperature_tolerance_percentage, duration_s, duration_tolerance_percentage) ON freezing_procedure_templates TO authenticated, bot_installation, delegated;
ALTER TABLE freezing_procedure_templates ENABLE ROW LEVEL SECURITY;
ALTER TABLE freezing_procedure_templates FORCE ROW LEVEL SECURITY;
CREATE POLICY freezing_procedure_templates_select ON freezing_procedure_templates FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY freezing_procedure_templates_insert ON freezing_procedure_templates FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace()) AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))) AND ((frozen_with_model_organization_namespace_id, frozen_with_model_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (frozen_with_model_namespace_id, frozen_with_model_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))) AND ((frozen_container_model_organization_namespace_id, frozen_container_model_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (frozen_container_model_namespace_id, frozen_container_model_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY freezing_procedure_templates_update ON freezing_procedure_templates FOR UPDATE TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))))
    WITH CHECK (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY freezing_procedure_templates_archived_insert ON freezing_procedure_templates AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived AND NOT frozen_with_model_archived AND NOT frozen_container_model_archived);
CREATE POLICY freezing_procedure_templates_archived_update ON freezing_procedure_templates AS RESTRICTIVE FOR UPDATE TO authenticated, bot_installation, delegated
    USING (NOT archived) WITH CHECK (NOT archived);
CREATE POLICY freezing_procedure_templates_blocked_select ON freezing_procedure_templates AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY freezing_procedure_templates_blocked_insert ON freezing_procedure_templates AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY freezing_procedure_templates_blocked_update ON freezing_procedure_templates AS RESTRICTIVE FOR UPDATE TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())))
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

CREATE TABLE freezing_procedures (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    FOREIGN KEY (namespace_id, id) REFERENCES procedures (namespace_id, id) ON DELETE CASCADE,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    freezing_procedure_template_namespace_id UUID NOT NULL,
    freezing_procedure_template_id UUID NOT NULL,
    freezing_procedure_template_organization_namespace_id UUID NOT NULL,
    freezing_procedure_template_organization_id UUID NOT NULL,
    FOREIGN KEY (freezing_procedure_template_namespace_id, freezing_procedure_template_id, freezing_procedure_template_organization_namespace_id, freezing_procedure_template_organization_id) REFERENCES freezing_procedure_templates (namespace_id, id, organization_namespace_id, organization_id),
    status_id TEXT NOT NULL DEFAULT 'planned',
    temperature_k DOUBLE PRECISION CHECK (temperature_k > 0.0 AND temperature_k < 'Infinity'::double precision),
    CHECK (status_id <> 'completed' OR temperature_k IS NOT NULL),
    FOREIGN KEY (namespace_id, id, freezing_procedure_template_namespace_id, freezing_procedure_template_id, status_id, organization_namespace_id, organization_id)
        REFERENCES procedures (namespace_id, id, procedure_template_namespace_id, procedure_template_id, status_id, organization_namespace_id, organization_id) ON DELETE CASCADE
        DEFERRABLE INITIALLY DEFERRED,
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    freezing_procedure_template_archived BOOLEAN NOT NULL DEFAULT FALSE,
    FOREIGN KEY (freezing_procedure_template_namespace_id, freezing_procedure_template_id, freezing_procedure_template_archived, freezing_procedure_template_organization_namespace_id, freezing_procedure_template_organization_id) REFERENCES freezing_procedure_templates (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (organization_namespace_id, organization_id, namespace_id, id, archived) REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE freezing_procedures IS 'Recorded execution of a freezing template.';
COMMENT ON COLUMN freezing_procedures.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN freezing_procedures.id IS 'Identity shared with the parent procedure.';
COMMENT ON COLUMN freezing_procedures.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN freezing_procedures.organization_id IS 'Organization containing the parent resource.';
COMMENT ON COLUMN freezing_procedures.freezing_procedure_template_namespace_id IS 'Namespace of `freezing_procedure_template_id`.';
COMMENT ON COLUMN freezing_procedures.freezing_procedure_template_id IS 'Typed template executed by this procedure.';
COMMENT ON COLUMN freezing_procedures.freezing_procedure_template_organization_namespace_id IS 'Namespace of `freezing_procedure_template_organization_id`.';
COMMENT ON COLUMN freezing_procedures.freezing_procedure_template_organization_id IS 'connetto organization owning the row named by `freezing_procedure_template_id`.';
COMMENT ON COLUMN freezing_procedures.status_id IS 'Execution status copied from the parent procedure.';
COMMENT ON COLUMN freezing_procedures.temperature_k IS 'Measured temperature k.';
COMMENT ON COLUMN freezing_procedures.archived IS 'Archive state inherited from this resource.';
COMMENT ON COLUMN freezing_procedures.freezing_procedure_template_archived IS 'Archive state of the row named by `freezing_procedure_template_id`.';
-- Supports lookups by `freezing_procedure_template_id` and the foreign key check from `freezing_procedure_templates`.
CREATE INDEX ON freezing_procedures (freezing_procedure_template_namespace_id, freezing_procedure_template_id);
INSERT INTO table_names (id) VALUES ('freezing_procedures');
UPDATE table_names SET instance_table_name_id = 'freezing_procedures'
    WHERE id = 'freezing_procedure_templates';
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'freezing_procedures'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id = 'procedures'
    UNION SELECT 'freezing_procedures', 'freezing_procedures';
-- Rejects a `freezing_procedures` row off the path of its procedure's `table_name_id` or inserted closed.
CREATE TRIGGER freezing_procedures_guard AFTER INSERT ON freezing_procedures
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_subtype();
-- Rejects a changed `freezing_procedures` row of a closed procedure.
CREATE TRIGGER freezing_procedures_guard_update AFTER UPDATE OF namespace_id, id, freezing_procedure_template_namespace_id, freezing_procedure_template_id, status_id, temperature_k ON freezing_procedures
    FOR EACH ROW WHEN (OLD.namespace_id IS DISTINCT FROM NEW.namespace_id
        OR OLD.id IS DISTINCT FROM NEW.id
        OR OLD.freezing_procedure_template_namespace_id IS DISTINCT FROM NEW.freezing_procedure_template_namespace_id
        OR OLD.freezing_procedure_template_id IS DISTINCT FROM NEW.freezing_procedure_template_id
        OR OLD.status_id IS DISTINCT FROM NEW.status_id
        OR OLD.temperature_k IS DISTINCT FROM NEW.temperature_k) EXECUTE FUNCTION guard_procedure_subtype();
-- Rejects deleting the `freezing_procedures` row of a closed procedure that still exists.
CREATE TRIGGER freezing_procedures_delete_guard BEFORE DELETE ON freezing_procedures
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_subtype();

-- Writes a procedure's new status into its `freezing_procedures` row, whose deferred
-- foreign key holds it equal to the procedure at commit.
CREATE FUNCTION copy_freezing_procedures_status() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    UPDATE public.freezing_procedures SET status_id = NEW.status_id WHERE namespace_id = NEW.namespace_id AND id = NEW.id;
    RETURN NULL;
END;
$$;
REVOKE ALL ON freezing_procedures FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT UPDATE (status_id) ON freezing_procedures TO aps_writer;
ALTER FUNCTION copy_freezing_procedures_status() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION copy_freezing_procedures_status() FROM PUBLIC;
-- Copies a changed procedure status into its `freezing_procedures` row.
CREATE TRIGGER procedures_status_copy_freezing_procedures AFTER UPDATE OF status_id ON procedures
    FOR EACH ROW WHEN (OLD.status_id IS DISTINCT FROM NEW.status_id) EXECUTE FUNCTION copy_freezing_procedures_status();

-- Rejects at commit a procedure without the `freezing_procedures` row its table requires.
CREATE FUNCTION require_freezing_procedures_row() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    row_namespace_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.namespace_id ELSE NEW.namespace_id END;
    row_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.id ELSE NEW.id END;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.procedures root
        JOIN public.table_name_ancestors path ON path.descendant_table_name_id = root.table_name_id
        WHERE root.namespace_id = row_namespace_id AND root.id = row_id AND path.ancestor_table_name_id = 'freezing_procedures'::public.table_kind
    ) AND NOT EXISTS (SELECT 1 FROM public.freezing_procedures row WHERE row.namespace_id = row_namespace_id AND row.id = row_id) THEN
        RAISE EXCEPTION '% names a table extending % but has no row there', row_id, 'freezing_procedures'
            USING ERRCODE = 'foreign_key_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_freezing_procedures_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_freezing_procedures_row() FROM PUBLIC;
-- Requires the `freezing_procedures` row of a procedure inserted with that table name.
CREATE CONSTRAINT TRIGGER freezing_procedures_row AFTER INSERT ON procedures
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'freezing_procedures')
    EXECUTE FUNCTION require_freezing_procedures_row();
-- Keeps a procedure from losing its `freezing_procedures` row.
CREATE CONSTRAINT TRIGGER freezing_procedures_kept AFTER DELETE ON freezing_procedures
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_freezing_procedures_row();

-- Copies its procedure's status into a new `freezing_procedures` row.
CREATE FUNCTION initialize_freezing_procedures_status() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    parent_status TEXT;
BEGIN
    SELECT procedure.status_id INTO parent_status
    FROM public.procedures procedure
    WHERE procedure.namespace_id = NEW.namespace_id AND procedure.id = NEW.id
        AND procedure.procedure_template_namespace_id = NEW.freezing_procedure_template_namespace_id AND procedure.procedure_template_id = NEW.freezing_procedure_template_id
        AND procedure.organization_namespace_id = NEW.organization_namespace_id AND procedure.organization_id = NEW.organization_id;
    IF FOUND THEN
        NEW.status_id := parent_status;
    END IF;
    RETURN NEW;
END;
$$;
ALTER FUNCTION initialize_freezing_procedures_status() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION initialize_freezing_procedures_status() FROM PUBLIC;
-- Gives a new `freezing_procedures` row the status of its procedure.
CREATE TRIGGER freezing_procedures_status_initialize BEFORE INSERT ON freezing_procedures
    FOR EACH ROW EXECUTE FUNCTION initialize_freezing_procedures_status();

GRANT SELECT, INSERT (namespace_id, id, organization_namespace_id, organization_id, freezing_procedure_template_namespace_id, freezing_procedure_template_id, freezing_procedure_template_organization_namespace_id, freezing_procedure_template_organization_id, temperature_k, archived, freezing_procedure_template_archived), UPDATE (temperature_k) ON freezing_procedures TO authenticated, bot_installation, delegated;
ALTER TABLE freezing_procedures ENABLE ROW LEVEL SECURITY;
ALTER TABLE freezing_procedures FORCE ROW LEVEL SECURITY;
CREATE POLICY freezing_procedures_select ON freezing_procedures FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY freezing_procedures_insert ON freezing_procedures FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace()) AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))) AND ((freezing_procedure_template_organization_namespace_id, freezing_procedure_template_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (freezing_procedure_template_namespace_id, freezing_procedure_template_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY freezing_procedures_archived_insert ON freezing_procedures AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived AND NOT freezing_procedure_template_archived);
CREATE POLICY freezing_procedures_blocked_select ON freezing_procedures AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY freezing_procedures_blocked_insert ON freezing_procedures AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY freezing_procedures_blocked_update ON freezing_procedures AS RESTRICTIVE FOR UPDATE TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())))
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

-- Records every change in connetto's `audit_events`.
CREATE TRIGGER freezing_procedure_templates_audit AFTER INSERT OR DELETE ON freezing_procedure_templates
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `freezing_procedure_templates` row in connetto's `audit_events`.
CREATE TRIGGER freezing_procedure_templates_update_audit AFTER UPDATE ON freezing_procedure_templates
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every new or deleted `freezing_procedures` row in connetto's `audit_events`.
CREATE TRIGGER freezing_procedures_audit AFTER INSERT OR DELETE ON freezing_procedures
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `freezing_procedures` row in connetto's `audit_events`.
CREATE TRIGGER freezing_procedures_update_audit AFTER UPDATE ON freezing_procedures
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
CREATE POLICY freezing_procedures_update ON freezing_procedures FOR UPDATE TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))))
    WITH CHECK (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY freezing_procedures_archived_update ON freezing_procedures AS RESTRICTIVE FOR UPDATE TO authenticated, bot_installation, delegated
    USING (NOT archived) WITH CHECK (NOT archived);
