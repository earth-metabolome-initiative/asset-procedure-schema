-- Migration: 011-centrifuge-procedures
-- Purpose: Typed centrifuge slots and execution records.
-- APS placement
-- `resources` of kind `'ownable'`
-- +-- procedure_templates -- centrifuge_procedure_templates
-- +-- procedures -- centrifuge_procedures
-- Slot | Role | Meaning
-- `centrifuged_with` | `instrument` | The centrifuge separates the contents.
-- `centrifuged_container` | `input` | The container remains after centrifugation.

CREATE TABLE centrifuge_procedure_templates (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    FOREIGN KEY (namespace_id, id) REFERENCES procedure_templates (namespace_id, id) ON DELETE CASCADE,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    centrifuged_with_slot_namespace_id UUID NOT NULL,
    centrifuged_with_slot_id UUID NOT NULL,
    centrifuged_with_model_namespace_id UUID NOT NULL,
    centrifuged_with_model_id UUID NOT NULL,
    centrifuged_with_model_organization_namespace_id UUID NOT NULL,
    centrifuged_with_model_organization_id UUID NOT NULL,
    FOREIGN KEY (centrifuged_with_model_namespace_id, centrifuged_with_model_id, centrifuged_with_model_organization_namespace_id, centrifuged_with_model_organization_id) REFERENCES centrifuge_models (namespace_id, id, organization_namespace_id, organization_id),
    centrifuged_with_slot_role_id TEXT GENERATED ALWAYS AS ('instrument') STORED NOT NULL,
    centrifuged_container_slot_namespace_id UUID NOT NULL,
    centrifuged_container_slot_id UUID NOT NULL,
    centrifuged_container_model_namespace_id UUID NOT NULL,
    centrifuged_container_model_id UUID NOT NULL,
    centrifuged_container_model_organization_namespace_id UUID NOT NULL,
    centrifuged_container_model_organization_id UUID NOT NULL,
    FOREIGN KEY (centrifuged_container_model_namespace_id, centrifuged_container_model_id, centrifuged_container_model_organization_namespace_id, centrifuged_container_model_organization_id) REFERENCES volumetric_container_models (namespace_id, id, organization_namespace_id, organization_id),
    centrifuged_container_slot_role_id TEXT GENERATED ALWAYS AS ('input') STORED NOT NULL,
    temperature_k DOUBLE PRECISION NOT NULL DEFAULT 293.15 CHECK (temperature_k > 0.0 AND temperature_k < 'Infinity'::double precision),
    temperature_tolerance_percentage DOUBLE PRECISION NOT NULL DEFAULT 1.0 CHECK ( temperature_tolerance_percentage > 0.0 AND temperature_tolerance_percentage <= 100.0 ),
    duration_s DOUBLE PRECISION NOT NULL DEFAULT 120.0 CHECK ( duration_s >= 30.0 AND duration_s <= 1800.0 ),
    duration_tolerance_percentage DOUBLE PRECISION NOT NULL DEFAULT 5.0 CHECK (duration_tolerance_percentage > 0.0 AND duration_tolerance_percentage <= 100.0),
    speed_rpm DOUBLE PRECISION NOT NULL DEFAULT 13000.0 CHECK ( speed_rpm >= 5000.0 AND speed_rpm <= 30000.0 ),
    speed_rpm_tolerance_percentage DOUBLE PRECISION NOT NULL DEFAULT 5.0 CHECK (speed_rpm_tolerance_percentage > 0.0 AND speed_rpm_tolerance_percentage <= 100.0),
    FOREIGN KEY (centrifuged_with_slot_namespace_id, centrifuged_with_slot_id, namespace_id, id, centrifuged_with_model_namespace_id, centrifuged_with_model_id, centrifuged_with_slot_role_id, organization_namespace_id, organization_id)
        REFERENCES procedure_template_slots (namespace_id, id, procedure_template_namespace_id, procedure_template_id, asset_model_namespace_id, asset_model_id, role_id, organization_namespace_id, organization_id) ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (centrifuged_container_slot_namespace_id, centrifuged_container_slot_id, namespace_id, id, centrifuged_container_model_namespace_id, centrifuged_container_model_id, centrifuged_container_slot_role_id, organization_namespace_id, organization_id)
        REFERENCES procedure_template_slots (namespace_id, id, procedure_template_namespace_id, procedure_template_id, asset_model_namespace_id, asset_model_id, role_id, organization_namespace_id, organization_id) ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED,
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    centrifuged_with_model_archived BOOLEAN NOT NULL DEFAULT FALSE,
    centrifuged_container_model_archived BOOLEAN NOT NULL DEFAULT FALSE,
    UNIQUE (namespace_id, id, organization_namespace_id, organization_id),
    UNIQUE (namespace_id, id, archived, organization_namespace_id, organization_id),
    FOREIGN KEY (centrifuged_with_model_namespace_id, centrifuged_with_model_id, centrifuged_with_model_archived, centrifuged_with_model_organization_namespace_id, centrifuged_with_model_organization_id) REFERENCES centrifuge_models (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (centrifuged_container_model_namespace_id, centrifuged_container_model_id, centrifuged_container_model_archived, centrifuged_container_model_organization_namespace_id, centrifuged_container_model_organization_id) REFERENCES volumetric_container_models (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (organization_namespace_id, organization_id, namespace_id, id, archived) REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE centrifuge_procedure_templates IS 'Typed slots and parameters for centrifuge.';
COMMENT ON COLUMN centrifuge_procedure_templates.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN centrifuge_procedure_templates.id IS 'Identity shared with the parent template.';
COMMENT ON COLUMN centrifuge_procedure_templates.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN centrifuge_procedure_templates.organization_id IS 'Organization containing the parent resource.';
COMMENT ON COLUMN centrifuge_procedure_templates.centrifuged_with_slot_namespace_id IS 'Namespace of `centrifuged_with_slot_id`.';
COMMENT ON COLUMN centrifuge_procedure_templates.centrifuged_with_slot_id IS 'Slot declaring the `centrifuged_with` assets.';
COMMENT ON COLUMN centrifuge_procedure_templates.centrifuged_with_model_namespace_id IS 'Namespace of `centrifuged_with_model_id`.';
COMMENT ON COLUMN centrifuge_procedure_templates.centrifuged_with_model_id IS 'Admissible model for the `centrifuged_with` slot.';
COMMENT ON COLUMN centrifuge_procedure_templates.centrifuged_with_model_organization_namespace_id IS 'Namespace of `centrifuged_with_model_organization_id`.';
COMMENT ON COLUMN centrifuge_procedure_templates.centrifuged_with_model_organization_id IS 'connetto organization owning the row named by `centrifuged_with_model_id`.';
COMMENT ON COLUMN centrifuge_procedure_templates.centrifuged_with_slot_role_id IS 'Required role of the `centrifuged_with` slot.';
COMMENT ON COLUMN centrifuge_procedure_templates.centrifuged_container_slot_namespace_id IS 'Namespace of `centrifuged_container_slot_id`.';
COMMENT ON COLUMN centrifuge_procedure_templates.centrifuged_container_slot_id IS 'Slot declaring the `centrifuged_container` assets.';
COMMENT ON COLUMN centrifuge_procedure_templates.centrifuged_container_model_namespace_id IS 'Namespace of `centrifuged_container_model_id`.';
COMMENT ON COLUMN centrifuge_procedure_templates.centrifuged_container_model_id IS 'Admissible model for the `centrifuged_container` slot.';
COMMENT ON COLUMN centrifuge_procedure_templates.centrifuged_container_model_organization_namespace_id IS 'Namespace of `centrifuged_container_model_organization_id`.';
COMMENT ON COLUMN centrifuge_procedure_templates.centrifuged_container_model_organization_id IS 'connetto organization owning the row named by `centrifuged_container_model_id`.';
COMMENT ON COLUMN centrifuge_procedure_templates.centrifuged_container_slot_role_id IS 'Required role of the `centrifuged_container` slot.';
COMMENT ON COLUMN centrifuge_procedure_templates.temperature_k IS 'Target temperature in kelvin.';
COMMENT ON COLUMN centrifuge_procedure_templates.temperature_tolerance_percentage IS 'Allowed temperature deviation as a percentage of the target.';
COMMENT ON COLUMN centrifuge_procedure_templates.duration_s IS 'Treatment duration in seconds.';
COMMENT ON COLUMN centrifuge_procedure_templates.duration_tolerance_percentage IS 'Allowed duration deviation as a percentage of the target.';
COMMENT ON COLUMN centrifuge_procedure_templates.speed_rpm IS 'Rotational speed in revolutions per minute.';
COMMENT ON COLUMN centrifuge_procedure_templates.speed_rpm_tolerance_percentage IS 'Allowed speed deviation as a percentage of the target.';
COMMENT ON COLUMN centrifuge_procedure_templates.archived IS 'Archive state inherited from this resource.';
COMMENT ON COLUMN centrifuge_procedure_templates.centrifuged_with_model_archived IS 'Archive state of the row named by `centrifuged_with_model_id`.';
COMMENT ON COLUMN centrifuge_procedure_templates.centrifuged_container_model_archived IS 'Archive state of the row named by `centrifuged_container_model_id`.';
-- Supports lookups by `centrifuged_container_model_id` and the foreign key check from `volumetric_container_models`.
CREATE INDEX ON centrifuge_procedure_templates (centrifuged_container_model_namespace_id, centrifuged_container_model_id);
-- Supports lookups by `centrifuged_with_model_id` and the foreign key check from `centrifuge_models`.
CREATE INDEX ON centrifuge_procedure_templates (centrifuged_with_model_namespace_id, centrifuged_with_model_id);
INSERT INTO table_names (id) VALUES ('centrifuge_procedure_templates');
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'centrifuge_procedure_templates'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id = 'procedure_templates'
    UNION SELECT 'centrifuge_procedure_templates', 'centrifuge_procedure_templates';
-- Rejects a `centrifuge_procedure_templates` row off the path of its template's `table_name_id` or of a template that is not a draft.
CREATE TRIGGER centrifuge_procedure_templates_guard AFTER INSERT ON centrifuge_procedure_templates
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_template_subtype();
-- Rejects a changed `centrifuge_procedure_templates` row of a template that is not a draft.
CREATE TRIGGER centrifuge_procedure_templates_guard_update AFTER UPDATE OF namespace_id, id, centrifuged_with_slot_namespace_id, centrifuged_with_slot_id, centrifuged_with_model_namespace_id, centrifuged_with_model_id, centrifuged_with_slot_role_id, centrifuged_container_slot_namespace_id, centrifuged_container_slot_id, centrifuged_container_model_namespace_id, centrifuged_container_model_id, centrifuged_container_slot_role_id, temperature_k, temperature_tolerance_percentage, duration_s, duration_tolerance_percentage, speed_rpm, speed_rpm_tolerance_percentage ON centrifuge_procedure_templates
    FOR EACH ROW WHEN ((OLD.namespace_id, OLD.id) IS DISTINCT FROM (NEW.namespace_id, NEW.id)
        OR (OLD.centrifuged_with_slot_namespace_id, OLD.centrifuged_with_slot_id) IS DISTINCT FROM (NEW.centrifuged_with_slot_namespace_id, NEW.centrifuged_with_slot_id)
        OR (OLD.centrifuged_with_model_namespace_id, OLD.centrifuged_with_model_id) IS DISTINCT FROM (NEW.centrifuged_with_model_namespace_id, NEW.centrifuged_with_model_id)
        OR OLD.centrifuged_with_slot_role_id IS DISTINCT FROM NEW.centrifuged_with_slot_role_id
        OR (OLD.centrifuged_container_slot_namespace_id, OLD.centrifuged_container_slot_id) IS DISTINCT FROM (NEW.centrifuged_container_slot_namespace_id, NEW.centrifuged_container_slot_id)
        OR (OLD.centrifuged_container_model_namespace_id, OLD.centrifuged_container_model_id) IS DISTINCT FROM (NEW.centrifuged_container_model_namespace_id, NEW.centrifuged_container_model_id)
        OR OLD.centrifuged_container_slot_role_id IS DISTINCT FROM NEW.centrifuged_container_slot_role_id
        OR OLD.temperature_k IS DISTINCT FROM NEW.temperature_k
        OR OLD.temperature_tolerance_percentage IS DISTINCT FROM NEW.temperature_tolerance_percentage
        OR OLD.duration_s IS DISTINCT FROM NEW.duration_s
        OR OLD.duration_tolerance_percentage IS DISTINCT FROM NEW.duration_tolerance_percentage
        OR OLD.speed_rpm IS DISTINCT FROM NEW.speed_rpm
        OR OLD.speed_rpm_tolerance_percentage IS DISTINCT FROM NEW.speed_rpm_tolerance_percentage) EXECUTE FUNCTION guard_procedure_template_subtype();
-- Rejects deleting the `centrifuge_procedure_templates` row of a template that is not a draft.
CREATE TRIGGER centrifuge_procedure_templates_delete_guard BEFORE DELETE ON centrifuge_procedure_templates
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_template_subtype();

-- Rejects at commit a template without the `centrifuge_procedure_templates` row its table requires.
CREATE FUNCTION require_centrifuge_procedure_templates_row() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    row_namespace_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.namespace_id ELSE NEW.namespace_id END;
    row_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.id ELSE NEW.id END;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.procedure_templates root
        JOIN public.table_name_ancestors path ON path.descendant_table_name_id = root.table_name_id
        WHERE (root.namespace_id, root.id) = (row_namespace_id, row_id) AND path.ancestor_table_name_id = 'centrifuge_procedure_templates'::public.table_kind
    ) AND NOT EXISTS (SELECT 1 FROM public.centrifuge_procedure_templates row WHERE (row.namespace_id, row.id) = (row_namespace_id, row_id)) THEN
        RAISE EXCEPTION '% names a table extending % but has no row there', row_id, 'centrifuge_procedure_templates'
            USING ERRCODE = 'foreign_key_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_centrifuge_procedure_templates_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_centrifuge_procedure_templates_row() FROM PUBLIC;
-- Requires the `centrifuge_procedure_templates` row of a template inserted with that table name.
CREATE CONSTRAINT TRIGGER centrifuge_procedure_templates_row AFTER INSERT ON procedure_templates
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'centrifuge_procedure_templates')
    EXECUTE FUNCTION require_centrifuge_procedure_templates_row();
-- Keeps a template from losing its `centrifuge_procedure_templates` row.
CREATE CONSTRAINT TRIGGER centrifuge_procedure_templates_kept AFTER DELETE ON centrifuge_procedure_templates
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_centrifuge_procedure_templates_row();

REVOKE ALL ON centrifuge_procedure_templates FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT, INSERT, UPDATE (temperature_k, temperature_tolerance_percentage, duration_s, duration_tolerance_percentage, speed_rpm, speed_rpm_tolerance_percentage) ON centrifuge_procedure_templates TO authenticated, bot_installation, delegated;
ALTER TABLE centrifuge_procedure_templates ENABLE ROW LEVEL SECURITY;
ALTER TABLE centrifuge_procedure_templates FORCE ROW LEVEL SECURITY;
CREATE POLICY centrifuge_procedure_templates_select ON centrifuge_procedure_templates FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY centrifuge_procedure_templates_insert ON centrifuge_procedure_templates FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace()) AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))) AND ((centrifuged_with_model_organization_namespace_id, centrifuged_with_model_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (centrifuged_with_model_namespace_id, centrifuged_with_model_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))) AND ((centrifuged_container_model_organization_namespace_id, centrifuged_container_model_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (centrifuged_container_model_namespace_id, centrifuged_container_model_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY centrifuge_procedure_templates_update ON centrifuge_procedure_templates FOR UPDATE TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))))
    WITH CHECK (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY centrifuge_procedure_templates_archived_insert ON centrifuge_procedure_templates AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived AND NOT centrifuged_with_model_archived AND NOT centrifuged_container_model_archived);
CREATE POLICY centrifuge_procedure_templates_archived_update ON centrifuge_procedure_templates AS RESTRICTIVE FOR UPDATE TO authenticated, bot_installation, delegated
    USING (NOT archived) WITH CHECK (NOT archived);
CREATE POLICY centrifuge_procedure_templates_blocked_select ON centrifuge_procedure_templates AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY centrifuge_procedure_templates_blocked_insert ON centrifuge_procedure_templates AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY centrifuge_procedure_templates_blocked_update ON centrifuge_procedure_templates AS RESTRICTIVE FOR UPDATE TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())))
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

CREATE TABLE centrifuge_procedures (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    FOREIGN KEY (namespace_id, id) REFERENCES procedures (namespace_id, id) ON DELETE CASCADE,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    centrifuge_procedure_template_namespace_id UUID NOT NULL,
    centrifuge_procedure_template_id UUID NOT NULL,
    centrifuge_procedure_template_organization_namespace_id UUID NOT NULL,
    centrifuge_procedure_template_organization_id UUID NOT NULL,
    FOREIGN KEY (centrifuge_procedure_template_namespace_id, centrifuge_procedure_template_id, centrifuge_procedure_template_organization_namespace_id, centrifuge_procedure_template_organization_id) REFERENCES centrifuge_procedure_templates (namespace_id, id, organization_namespace_id, organization_id),
    status_id TEXT NOT NULL DEFAULT 'planned',
    temperature_k DOUBLE PRECISION CHECK (temperature_k > 0.0 AND temperature_k < 'Infinity'::double precision),
    CHECK (status_id <> 'completed' OR temperature_k IS NOT NULL),
    speed_rpm DOUBLE PRECISION CHECK (speed_rpm >= 0.0 AND speed_rpm < 'Infinity'::double precision),
    CHECK (status_id <> 'completed' OR speed_rpm IS NOT NULL),
    FOREIGN KEY (namespace_id, id, centrifuge_procedure_template_namespace_id, centrifuge_procedure_template_id, status_id, organization_namespace_id, organization_id)
        REFERENCES procedures (namespace_id, id, procedure_template_namespace_id, procedure_template_id, status_id, organization_namespace_id, organization_id) ON DELETE CASCADE
        DEFERRABLE INITIALLY DEFERRED,
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    centrifuge_procedure_template_archived BOOLEAN NOT NULL DEFAULT FALSE,
    FOREIGN KEY (centrifuge_procedure_template_namespace_id, centrifuge_procedure_template_id, centrifuge_procedure_template_archived, centrifuge_procedure_template_organization_namespace_id, centrifuge_procedure_template_organization_id) REFERENCES centrifuge_procedure_templates (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (organization_namespace_id, organization_id, namespace_id, id, archived) REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE centrifuge_procedures IS 'Recorded execution of a centrifuge template.';
COMMENT ON COLUMN centrifuge_procedures.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN centrifuge_procedures.id IS 'Identity shared with the parent procedure.';
COMMENT ON COLUMN centrifuge_procedures.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN centrifuge_procedures.organization_id IS 'Organization containing the parent resource.';
COMMENT ON COLUMN centrifuge_procedures.centrifuge_procedure_template_namespace_id IS 'Namespace of `centrifuge_procedure_template_id`.';
COMMENT ON COLUMN centrifuge_procedures.centrifuge_procedure_template_id IS 'Typed template executed by this procedure.';
COMMENT ON COLUMN centrifuge_procedures.centrifuge_procedure_template_organization_namespace_id IS 'Namespace of `centrifuge_procedure_template_organization_id`.';
COMMENT ON COLUMN centrifuge_procedures.centrifuge_procedure_template_organization_id IS 'connetto organization owning the row named by `centrifuge_procedure_template_id`.';
COMMENT ON COLUMN centrifuge_procedures.status_id IS 'Execution status copied from the parent procedure.';
COMMENT ON COLUMN centrifuge_procedures.temperature_k IS 'Measured temperature k.';
COMMENT ON COLUMN centrifuge_procedures.speed_rpm IS 'Measured speed rpm.';
COMMENT ON COLUMN centrifuge_procedures.archived IS 'Archive state inherited from this resource.';
COMMENT ON COLUMN centrifuge_procedures.centrifuge_procedure_template_archived IS 'Archive state of the row named by `centrifuge_procedure_template_id`.';
-- Supports lookups by `centrifuge_procedure_template_id` and the foreign key check from `centrifuge_procedure_templates`.
CREATE INDEX ON centrifuge_procedures (centrifuge_procedure_template_namespace_id, centrifuge_procedure_template_id);
INSERT INTO table_names (id) VALUES ('centrifuge_procedures');
UPDATE table_names SET instance_table_name_id = 'centrifuge_procedures'
    WHERE id = 'centrifuge_procedure_templates';
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'centrifuge_procedures'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id = 'procedures'
    UNION SELECT 'centrifuge_procedures', 'centrifuge_procedures';
-- Rejects a `centrifuge_procedures` row off the path of its procedure's `table_name_id` or inserted closed.
CREATE TRIGGER centrifuge_procedures_guard AFTER INSERT ON centrifuge_procedures
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_subtype();
-- Rejects a changed `centrifuge_procedures` row of a closed procedure.
CREATE TRIGGER centrifuge_procedures_guard_update AFTER UPDATE OF namespace_id, id, centrifuge_procedure_template_namespace_id, centrifuge_procedure_template_id, status_id, temperature_k, speed_rpm ON centrifuge_procedures
    FOR EACH ROW WHEN ((OLD.namespace_id, OLD.id) IS DISTINCT FROM (NEW.namespace_id, NEW.id)
        OR (OLD.centrifuge_procedure_template_namespace_id, OLD.centrifuge_procedure_template_id) IS DISTINCT FROM (NEW.centrifuge_procedure_template_namespace_id, NEW.centrifuge_procedure_template_id)
        OR OLD.status_id IS DISTINCT FROM NEW.status_id
        OR OLD.temperature_k IS DISTINCT FROM NEW.temperature_k
        OR OLD.speed_rpm IS DISTINCT FROM NEW.speed_rpm) EXECUTE FUNCTION guard_procedure_subtype();
-- Rejects deleting the `centrifuge_procedures` row of a closed procedure that still exists.
CREATE TRIGGER centrifuge_procedures_delete_guard BEFORE DELETE ON centrifuge_procedures
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_subtype();

-- Writes a procedure's new status into its `centrifuge_procedures` row, whose deferred
-- foreign key holds it equal to the procedure at commit.
CREATE FUNCTION copy_centrifuge_procedures_status() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    UPDATE public.centrifuge_procedures SET status_id = NEW.status_id WHERE (namespace_id, id) = (NEW.namespace_id, NEW.id);
    RETURN NULL;
END;
$$;
REVOKE ALL ON centrifuge_procedures FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT UPDATE (status_id) ON centrifuge_procedures TO aps_writer;
ALTER FUNCTION copy_centrifuge_procedures_status() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION copy_centrifuge_procedures_status() FROM PUBLIC;
-- Copies a changed procedure status into its `centrifuge_procedures` row.
CREATE TRIGGER procedures_status_copy_centrifuge_procedures AFTER UPDATE OF status_id ON procedures
    FOR EACH ROW WHEN (OLD.status_id IS DISTINCT FROM NEW.status_id) EXECUTE FUNCTION copy_centrifuge_procedures_status();

-- Rejects at commit a procedure without the `centrifuge_procedures` row its table requires.
CREATE FUNCTION require_centrifuge_procedures_row() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    row_namespace_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.namespace_id ELSE NEW.namespace_id END;
    row_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.id ELSE NEW.id END;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.procedures root
        JOIN public.table_name_ancestors path ON path.descendant_table_name_id = root.table_name_id
        WHERE (root.namespace_id, root.id) = (row_namespace_id, row_id) AND path.ancestor_table_name_id = 'centrifuge_procedures'::public.table_kind
    ) AND NOT EXISTS (SELECT 1 FROM public.centrifuge_procedures row WHERE (row.namespace_id, row.id) = (row_namespace_id, row_id)) THEN
        RAISE EXCEPTION '% names a table extending % but has no row there', row_id, 'centrifuge_procedures'
            USING ERRCODE = 'foreign_key_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_centrifuge_procedures_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_centrifuge_procedures_row() FROM PUBLIC;
-- Requires the `centrifuge_procedures` row of a procedure inserted with that table name.
CREATE CONSTRAINT TRIGGER centrifuge_procedures_row AFTER INSERT ON procedures
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'centrifuge_procedures')
    EXECUTE FUNCTION require_centrifuge_procedures_row();
-- Keeps a procedure from losing its `centrifuge_procedures` row.
CREATE CONSTRAINT TRIGGER centrifuge_procedures_kept AFTER DELETE ON centrifuge_procedures
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_centrifuge_procedures_row();

-- Copies its procedure's status into a new `centrifuge_procedures` row.
CREATE FUNCTION initialize_centrifuge_procedures_status() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    parent_status TEXT;
BEGIN
    SELECT procedure.status_id INTO parent_status
    FROM public.procedures procedure
    WHERE (procedure.namespace_id, procedure.id) = (NEW.namespace_id, NEW.id)
        AND (procedure.procedure_template_namespace_id, procedure.procedure_template_id) = (NEW.centrifuge_procedure_template_namespace_id, NEW.centrifuge_procedure_template_id)
        AND (procedure.organization_namespace_id, procedure.organization_id) = (NEW.organization_namespace_id, NEW.organization_id);
    IF FOUND THEN
        NEW.status_id := parent_status;
    END IF;
    RETURN NEW;
END;
$$;
ALTER FUNCTION initialize_centrifuge_procedures_status() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION initialize_centrifuge_procedures_status() FROM PUBLIC;
-- Gives a new `centrifuge_procedures` row the status of its procedure.
CREATE TRIGGER centrifuge_procedures_status_initialize BEFORE INSERT ON centrifuge_procedures
    FOR EACH ROW EXECUTE FUNCTION initialize_centrifuge_procedures_status();

GRANT SELECT, INSERT (namespace_id, id, organization_namespace_id, organization_id, centrifuge_procedure_template_namespace_id, centrifuge_procedure_template_id, centrifuge_procedure_template_organization_namespace_id, centrifuge_procedure_template_organization_id, temperature_k, speed_rpm, archived, centrifuge_procedure_template_archived), UPDATE (temperature_k, speed_rpm) ON centrifuge_procedures TO authenticated, bot_installation, delegated;
ALTER TABLE centrifuge_procedures ENABLE ROW LEVEL SECURITY;
ALTER TABLE centrifuge_procedures FORCE ROW LEVEL SECURITY;
CREATE POLICY centrifuge_procedures_select ON centrifuge_procedures FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY centrifuge_procedures_insert ON centrifuge_procedures FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace()) AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))) AND ((centrifuge_procedure_template_organization_namespace_id, centrifuge_procedure_template_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (centrifuge_procedure_template_namespace_id, centrifuge_procedure_template_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY centrifuge_procedures_archived_insert ON centrifuge_procedures AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived AND NOT centrifuge_procedure_template_archived);
CREATE POLICY centrifuge_procedures_blocked_select ON centrifuge_procedures AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY centrifuge_procedures_blocked_insert ON centrifuge_procedures AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY centrifuge_procedures_blocked_update ON centrifuge_procedures AS RESTRICTIVE FOR UPDATE TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())))
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

-- Records every change in connetto's `audit_events`.
CREATE TRIGGER centrifuge_procedure_templates_audit AFTER INSERT OR DELETE ON centrifuge_procedure_templates
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `centrifuge_procedure_templates` row in connetto's `audit_events`.
CREATE TRIGGER centrifuge_procedure_templates_update_audit AFTER UPDATE ON centrifuge_procedure_templates
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every new or deleted `centrifuge_procedures` row in connetto's `audit_events`.
CREATE TRIGGER centrifuge_procedures_audit AFTER INSERT OR DELETE ON centrifuge_procedures
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `centrifuge_procedures` row in connetto's `audit_events`.
CREATE TRIGGER centrifuge_procedures_update_audit AFTER UPDATE ON centrifuge_procedures
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
CREATE POLICY centrifuge_procedures_update ON centrifuge_procedures FOR UPDATE TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))))
    WITH CHECK (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY centrifuge_procedures_archived_update ON centrifuge_procedures AS RESTRICTIVE FOR UPDATE TO authenticated, bot_installation, delegated
    USING (NOT archived) WITH CHECK (NOT archived);
