-- Migration: 007-geolocation-procedures
-- Purpose: Geolocation runs recording a WGS 84 position as their own value, with optional device and located asset slots.
-- APS placement
-- `resources` of kind `'ownable'`
-- +-- procedure_templates -- geopositioning_procedure_templates
-- +-- procedures -- geopositioning_procedures
-- Slot | Role | Meaning
-- `geopositioned_with` | `instrument` | The device measures position, when the template names one.
-- `geopositioned_asset` | `input` | The located asset survives measurement, when the template names one.

CREATE TABLE geopositioning_procedure_templates (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    FOREIGN KEY (namespace_id, id) REFERENCES procedure_templates (namespace_id, id) ON DELETE CASCADE,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    geopositioned_with_slot_namespace_id UUID,
    geopositioned_with_slot_id UUID,
    geopositioned_with_model_namespace_id UUID,
    geopositioned_with_model_id UUID,
    geopositioned_with_model_organization_namespace_id UUID,
    geopositioned_with_model_organization_id UUID,
    CHECK ((geopositioned_with_model_organization_namespace_id IS NULL) = (geopositioned_with_model_id IS NULL)),
    CHECK ((geopositioned_with_model_organization_id IS NULL) = (geopositioned_with_model_id IS NULL)),
    CHECK ((geopositioned_with_slot_id IS NULL) = (geopositioned_with_slot_namespace_id IS NULL)
        AND (geopositioned_with_slot_id IS NULL) = (geopositioned_with_model_namespace_id IS NULL)
        AND (geopositioned_with_slot_id IS NULL) = (geopositioned_with_model_id IS NULL)),
    FOREIGN KEY (geopositioned_with_model_namespace_id, geopositioned_with_model_id, geopositioned_with_model_organization_namespace_id, geopositioned_with_model_organization_id) REFERENCES geopositioning_device_models (namespace_id, id, organization_namespace_id, organization_id),
    geopositioned_with_slot_role_id TEXT GENERATED ALWAYS AS (CASE WHEN geopositioned_with_slot_id IS NOT NULL THEN 'instrument' END) STORED,
    geopositioned_asset_slot_namespace_id UUID,
    geopositioned_asset_slot_id UUID,
    geopositioned_asset_model_namespace_id UUID,
    geopositioned_asset_model_id UUID,
    geopositioned_asset_model_organization_namespace_id UUID,
    geopositioned_asset_model_organization_id UUID,
    CHECK ((geopositioned_asset_model_organization_namespace_id IS NULL) = (geopositioned_asset_model_id IS NULL)),
    CHECK ((geopositioned_asset_model_organization_id IS NULL) = (geopositioned_asset_model_id IS NULL)),
    CHECK ((geopositioned_asset_slot_id IS NULL) = (geopositioned_asset_slot_namespace_id IS NULL)
        AND (geopositioned_asset_slot_id IS NULL) = (geopositioned_asset_model_namespace_id IS NULL)
        AND (geopositioned_asset_slot_id IS NULL) = (geopositioned_asset_model_id IS NULL)),
    FOREIGN KEY (geopositioned_asset_model_namespace_id, geopositioned_asset_model_id, geopositioned_asset_model_organization_namespace_id, geopositioned_asset_model_organization_id) REFERENCES physical_asset_models (namespace_id, id, organization_namespace_id, organization_id),
    geopositioned_asset_slot_role_id TEXT GENERATED ALWAYS AS (CASE WHEN geopositioned_asset_slot_id IS NOT NULL THEN 'input' END) STORED,
    FOREIGN KEY (geopositioned_with_slot_namespace_id, geopositioned_with_slot_id, namespace_id, id, geopositioned_with_model_namespace_id, geopositioned_with_model_id, geopositioned_with_slot_role_id, organization_namespace_id, organization_id)
        REFERENCES procedure_template_slots (namespace_id, id, procedure_template_namespace_id, procedure_template_id, asset_model_namespace_id, asset_model_id, role_id, organization_namespace_id, organization_id) ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (geopositioned_asset_slot_namespace_id, geopositioned_asset_slot_id, namespace_id, id, geopositioned_asset_model_namespace_id, geopositioned_asset_model_id, geopositioned_asset_slot_role_id, organization_namespace_id, organization_id)
        REFERENCES procedure_template_slots (namespace_id, id, procedure_template_namespace_id, procedure_template_id, asset_model_namespace_id, asset_model_id, role_id, organization_namespace_id, organization_id) ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED,
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    geopositioned_with_model_archived BOOLEAN NOT NULL DEFAULT FALSE,
    geopositioned_asset_model_archived BOOLEAN NOT NULL DEFAULT FALSE,
    UNIQUE (namespace_id, id, organization_namespace_id, organization_id),
    UNIQUE (namespace_id, id, archived, organization_namespace_id, organization_id),
    FOREIGN KEY (geopositioned_with_model_namespace_id, geopositioned_with_model_id, geopositioned_with_model_archived, geopositioned_with_model_organization_namespace_id, geopositioned_with_model_organization_id) REFERENCES geopositioning_device_models (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (geopositioned_asset_model_namespace_id, geopositioned_asset_model_id, geopositioned_asset_model_archived, geopositioned_asset_model_organization_namespace_id, geopositioned_asset_model_organization_id) REFERENCES physical_asset_models (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (organization_namespace_id, organization_id, namespace_id, id, archived) REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE geopositioning_procedure_templates IS 'Typed slots and parameters for geopositioning.';
COMMENT ON COLUMN geopositioning_procedure_templates.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN geopositioning_procedure_templates.id IS 'Identity shared with the parent template.';
COMMENT ON COLUMN geopositioning_procedure_templates.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN geopositioning_procedure_templates.organization_id IS 'Organization containing the parent resource.';
COMMENT ON COLUMN geopositioning_procedure_templates.geopositioned_with_slot_namespace_id IS 'Namespace of `geopositioned_with_slot_id`.';
COMMENT ON COLUMN geopositioning_procedure_templates.geopositioned_with_slot_id IS 'Slot declaring the `geopositioned_with` assets, absent when the template names no device.';
COMMENT ON COLUMN geopositioning_procedure_templates.geopositioned_with_model_namespace_id IS 'Namespace of `geopositioned_with_model_id`.';
COMMENT ON COLUMN geopositioning_procedure_templates.geopositioned_with_model_id IS 'Admissible model for the `geopositioned_with` slot.';
COMMENT ON COLUMN geopositioning_procedure_templates.geopositioned_with_model_organization_namespace_id IS 'Namespace of `geopositioned_with_model_organization_id`.';
COMMENT ON COLUMN geopositioning_procedure_templates.geopositioned_with_model_organization_id IS 'connetto organization owning the row named by `geopositioned_with_model_id`.';
COMMENT ON COLUMN geopositioning_procedure_templates.geopositioned_with_slot_role_id IS 'Required role of the `geopositioned_with` slot, absent with the slot.';
COMMENT ON COLUMN geopositioning_procedure_templates.geopositioned_asset_slot_namespace_id IS 'Namespace of `geopositioned_asset_slot_id`.';
COMMENT ON COLUMN geopositioning_procedure_templates.geopositioned_asset_slot_id IS 'Slot declaring the `geopositioned_asset` assets, absent when the template locates no asset.';
COMMENT ON COLUMN geopositioning_procedure_templates.geopositioned_asset_model_namespace_id IS 'Namespace of `geopositioned_asset_model_id`.';
COMMENT ON COLUMN geopositioning_procedure_templates.geopositioned_asset_model_id IS 'Admissible model for the `geopositioned_asset` slot.';
COMMENT ON COLUMN geopositioning_procedure_templates.geopositioned_asset_model_organization_namespace_id IS 'Namespace of `geopositioned_asset_model_organization_id`.';
COMMENT ON COLUMN geopositioning_procedure_templates.geopositioned_asset_model_organization_id IS 'connetto organization owning the row named by `geopositioned_asset_model_id`.';
COMMENT ON COLUMN geopositioning_procedure_templates.geopositioned_asset_slot_role_id IS 'Required role of the `geopositioned_asset` slot, absent with the slot.';
COMMENT ON COLUMN geopositioning_procedure_templates.archived IS 'Archive state inherited from this resource.';
COMMENT ON COLUMN geopositioning_procedure_templates.geopositioned_with_model_archived IS 'Archive state of the row named by `geopositioned_with_model_id`.';
COMMENT ON COLUMN geopositioning_procedure_templates.geopositioned_asset_model_archived IS 'Archive state of the row named by `geopositioned_asset_model_id`.';
-- Supports lookups by `geopositioned_asset_model_id` and the foreign key check from `physical_asset_models`.
CREATE INDEX ON geopositioning_procedure_templates (geopositioned_asset_model_namespace_id, geopositioned_asset_model_id);
-- Supports lookups by `geopositioned_with_model_id` and the foreign key check from `geopositioning_device_models`.
CREATE INDEX ON geopositioning_procedure_templates (geopositioned_with_model_namespace_id, geopositioned_with_model_id);
INSERT INTO table_names (id) VALUES ('geopositioning_procedure_templates');
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'geopositioning_procedure_templates'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id = 'procedure_templates'
    UNION SELECT 'geopositioning_procedure_templates', 'geopositioning_procedure_templates';
-- Rejects a `geopositioning_procedure_templates` row off the path of its template's `table_name_id` or of a template that is not a draft.
CREATE TRIGGER geopositioning_procedure_templates_guard AFTER INSERT ON geopositioning_procedure_templates
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_template_subtype();
-- Rejects a changed `geopositioning_procedure_templates` row of a template that is not a draft.
CREATE TRIGGER geopositioning_procedure_templates_guard_update AFTER UPDATE OF namespace_id, id, geopositioned_with_slot_namespace_id, geopositioned_with_slot_id, geopositioned_with_model_namespace_id, geopositioned_with_model_id, geopositioned_with_slot_role_id, geopositioned_asset_slot_namespace_id, geopositioned_asset_slot_id, geopositioned_asset_model_namespace_id, geopositioned_asset_model_id, geopositioned_asset_slot_role_id ON geopositioning_procedure_templates
    FOR EACH ROW WHEN (OLD.namespace_id IS DISTINCT FROM NEW.namespace_id
        OR OLD.id IS DISTINCT FROM NEW.id
        OR OLD.geopositioned_with_slot_namespace_id IS DISTINCT FROM NEW.geopositioned_with_slot_namespace_id
        OR OLD.geopositioned_with_slot_id IS DISTINCT FROM NEW.geopositioned_with_slot_id
        OR OLD.geopositioned_with_model_namespace_id IS DISTINCT FROM NEW.geopositioned_with_model_namespace_id
        OR OLD.geopositioned_with_model_id IS DISTINCT FROM NEW.geopositioned_with_model_id
        OR OLD.geopositioned_with_slot_role_id IS DISTINCT FROM NEW.geopositioned_with_slot_role_id
        OR OLD.geopositioned_asset_slot_namespace_id IS DISTINCT FROM NEW.geopositioned_asset_slot_namespace_id
        OR OLD.geopositioned_asset_slot_id IS DISTINCT FROM NEW.geopositioned_asset_slot_id
        OR OLD.geopositioned_asset_model_namespace_id IS DISTINCT FROM NEW.geopositioned_asset_model_namespace_id
        OR OLD.geopositioned_asset_model_id IS DISTINCT FROM NEW.geopositioned_asset_model_id
        OR OLD.geopositioned_asset_slot_role_id IS DISTINCT FROM NEW.geopositioned_asset_slot_role_id) EXECUTE FUNCTION guard_procedure_template_subtype();
-- Rejects deleting the `geopositioning_procedure_templates` row of a template that is not a draft.
CREATE TRIGGER geopositioning_procedure_templates_delete_guard BEFORE DELETE ON geopositioning_procedure_templates
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_template_subtype();

-- Rejects at commit a template without the `geopositioning_procedure_templates` row its table requires.
CREATE FUNCTION require_geopositioning_procedure_templates_row() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    row_namespace_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.namespace_id ELSE NEW.namespace_id END;
    row_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.id ELSE NEW.id END;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.procedure_templates root
        JOIN public.table_name_ancestors path ON path.descendant_table_name_id = root.table_name_id
        WHERE root.namespace_id = row_namespace_id AND root.id = row_id AND path.ancestor_table_name_id = 'geopositioning_procedure_templates'::public.table_kind
    ) AND NOT EXISTS (SELECT 1 FROM public.geopositioning_procedure_templates row WHERE row.namespace_id = row_namespace_id AND row.id = row_id) THEN
        RAISE EXCEPTION '% names a table extending % but has no row there', row_id, 'geopositioning_procedure_templates'
            USING ERRCODE = 'foreign_key_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_geopositioning_procedure_templates_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_geopositioning_procedure_templates_row() FROM PUBLIC;
-- Requires the `geopositioning_procedure_templates` row of a template inserted with that table name.
CREATE CONSTRAINT TRIGGER geopositioning_procedure_templates_row AFTER INSERT ON procedure_templates
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'geopositioning_procedure_templates')
    EXECUTE FUNCTION require_geopositioning_procedure_templates_row();
-- Keeps a template from losing its `geopositioning_procedure_templates` row.
CREATE CONSTRAINT TRIGGER geopositioning_procedure_templates_kept AFTER DELETE ON geopositioning_procedure_templates
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_geopositioning_procedure_templates_row();

REVOKE ALL ON geopositioning_procedure_templates FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT, INSERT ON geopositioning_procedure_templates TO authenticated, bot_installation, delegated;
ALTER TABLE geopositioning_procedure_templates ENABLE ROW LEVEL SECURITY;
ALTER TABLE geopositioning_procedure_templates FORCE ROW LEVEL SECURITY;
CREATE POLICY geopositioning_procedure_templates_select ON geopositioning_procedure_templates FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY geopositioning_procedure_templates_insert ON geopositioning_procedure_templates FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace()) AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND (geopositioned_with_model_id IS NULL OR ((geopositioned_with_model_organization_namespace_id, geopositioned_with_model_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (geopositioned_with_model_namespace_id, geopositioned_with_model_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))))
        AND (geopositioned_asset_model_id IS NULL OR ((geopositioned_asset_model_organization_namespace_id, geopositioned_asset_model_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (geopositioned_asset_model_namespace_id, geopositioned_asset_model_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE)))));
CREATE POLICY geopositioning_procedure_templates_archived_insert ON geopositioning_procedure_templates AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived AND NOT geopositioned_with_model_archived AND NOT geopositioned_asset_model_archived);
CREATE POLICY geopositioning_procedure_templates_blocked_select ON geopositioning_procedure_templates AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY geopositioning_procedure_templates_blocked_insert ON geopositioning_procedure_templates AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

CREATE TABLE geopositioning_procedures (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    FOREIGN KEY (namespace_id, id) REFERENCES procedures (namespace_id, id) ON DELETE CASCADE,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    geopositioning_procedure_template_namespace_id UUID NOT NULL,
    geopositioning_procedure_template_id UUID NOT NULL,
    geopositioning_procedure_template_organization_namespace_id UUID NOT NULL,
    geopositioning_procedure_template_organization_id UUID NOT NULL,
    FOREIGN KEY (geopositioning_procedure_template_namespace_id, geopositioning_procedure_template_id, geopositioning_procedure_template_organization_namespace_id, geopositioning_procedure_template_organization_id) REFERENCES geopositioning_procedure_templates (namespace_id, id, organization_namespace_id, organization_id),
    status_id TEXT NOT NULL DEFAULT 'planned',
    location GEOGRAPHY(POINT, 4326),
    method_id TEXT REFERENCES geolocation_methods (id),
    horizontal_accuracy_m DOUBLE PRECISION CHECK (horizontal_accuracy_m > 0.0 AND horizontal_accuracy_m < 'Infinity'::double precision),
    altitude_m DOUBLE PRECISION CHECK (altitude_m > '-Infinity'::double precision AND altitude_m < 'Infinity'::double precision),
    vertical_accuracy_m DOUBLE PRECISION CHECK (vertical_accuracy_m > 0.0 AND vertical_accuracy_m < 'Infinity'::double precision),
    fixed_at TIMESTAMPTZ CHECK (fixed_at <= now() + interval '5 minutes'),
    CHECK (location IS NOT NULL OR (method_id IS NULL AND horizontal_accuracy_m IS NULL AND altitude_m IS NULL AND fixed_at IS NULL)),
    CHECK (altitude_m IS NOT NULL OR vertical_accuracy_m IS NULL),
    FOREIGN KEY (namespace_id, id, geopositioning_procedure_template_namespace_id, geopositioning_procedure_template_id, status_id, organization_namespace_id, organization_id)
        REFERENCES procedures (namespace_id, id, procedure_template_namespace_id, procedure_template_id, status_id, organization_namespace_id, organization_id) ON DELETE CASCADE
        DEFERRABLE INITIALLY DEFERRED,
    CHECK (status_id <> 'completed' OR location IS NOT NULL),
    CHECK (status_id <> 'completed' OR method_id IS NOT NULL),
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    geopositioning_procedure_template_archived BOOLEAN NOT NULL DEFAULT FALSE,
    FOREIGN KEY (geopositioning_procedure_template_namespace_id, geopositioning_procedure_template_id, geopositioning_procedure_template_archived, geopositioning_procedure_template_organization_namespace_id, geopositioning_procedure_template_organization_id) REFERENCES geopositioning_procedure_templates (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (organization_namespace_id, organization_id, namespace_id, id, archived) REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE geopositioning_procedures IS 'Recorded execution of a geopositioning template.';
COMMENT ON COLUMN geopositioning_procedures.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN geopositioning_procedures.id IS 'Identity shared with the parent procedure.';
COMMENT ON COLUMN geopositioning_procedures.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN geopositioning_procedures.organization_id IS 'Organization containing the parent resource.';
COMMENT ON COLUMN geopositioning_procedures.geopositioning_procedure_template_namespace_id IS 'Namespace of `geopositioning_procedure_template_id`.';
COMMENT ON COLUMN geopositioning_procedures.geopositioning_procedure_template_id IS 'Typed template executed by this procedure.';
COMMENT ON COLUMN geopositioning_procedures.geopositioning_procedure_template_organization_namespace_id IS 'Namespace of `geopositioning_procedure_template_organization_id`.';
COMMENT ON COLUMN geopositioning_procedures.geopositioning_procedure_template_organization_id IS 'connetto organization owning the row named by `geopositioning_procedure_template_id`.';
COMMENT ON COLUMN geopositioning_procedures.status_id IS 'Execution status copied from the parent procedure.';
COMMENT ON COLUMN geopositioning_procedures.location IS 'Measured position in the WGS 84 reference system.';
COMMENT ON COLUMN geopositioning_procedures.method_id IS 'How the position was obtained.';
COMMENT ON COLUMN geopositioning_procedures.horizontal_accuracy_m IS 'Radius in meters around `location` holding the true position with the confidence the source reports.';
COMMENT ON COLUMN geopositioning_procedures.altitude_m IS 'Height in meters above the WGS 84 ellipsoid that the fix reports.';
COMMENT ON COLUMN geopositioning_procedures.vertical_accuracy_m IS 'Uncertainty in meters of `altitude_m`.';
COMMENT ON COLUMN geopositioning_procedures.fixed_at IS 'When the source obtained the position.';
COMMENT ON COLUMN geopositioning_procedures.archived IS 'Archive state inherited from this resource.';
COMMENT ON COLUMN geopositioning_procedures.geopositioning_procedure_template_archived IS 'Archive state of the row named by `geopositioning_procedure_template_id`.';
-- Supports lookups by `geopositioning_procedure_template_id` and the foreign key check from `geopositioning_procedure_templates`.
CREATE INDEX ON geopositioning_procedures (geopositioning_procedure_template_namespace_id, geopositioning_procedure_template_id);
-- Supports lookups by `method_id` and the foreign key check from `geolocation_methods`.
CREATE INDEX ON geopositioning_procedures (method_id);
INSERT INTO table_names (id) VALUES ('geopositioning_procedures');
UPDATE table_names SET instance_table_name_id = 'geopositioning_procedures'
    WHERE id = 'geopositioning_procedure_templates';
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'geopositioning_procedures'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id = 'procedures'
    UNION SELECT 'geopositioning_procedures', 'geopositioning_procedures';
-- Rejects a `geopositioning_procedures` row off the path of its procedure's `table_name_id` or inserted closed.
CREATE TRIGGER geopositioning_procedures_guard AFTER INSERT ON geopositioning_procedures
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_subtype();
-- Rejects a changed `geopositioning_procedures` row of a closed procedure.
CREATE TRIGGER geopositioning_procedures_guard_update AFTER UPDATE OF namespace_id, id, geopositioning_procedure_template_namespace_id, geopositioning_procedure_template_id, status_id, location, method_id, horizontal_accuracy_m, altitude_m, vertical_accuracy_m, fixed_at ON geopositioning_procedures
    FOR EACH ROW WHEN (OLD.namespace_id IS DISTINCT FROM NEW.namespace_id
        OR OLD.id IS DISTINCT FROM NEW.id
        OR OLD.geopositioning_procedure_template_namespace_id IS DISTINCT FROM NEW.geopositioning_procedure_template_namespace_id
        OR OLD.geopositioning_procedure_template_id IS DISTINCT FROM NEW.geopositioning_procedure_template_id
        OR OLD.status_id IS DISTINCT FROM NEW.status_id
        OR OLD.location IS DISTINCT FROM NEW.location
        OR OLD.method_id IS DISTINCT FROM NEW.method_id
        OR OLD.horizontal_accuracy_m IS DISTINCT FROM NEW.horizontal_accuracy_m
        OR OLD.altitude_m IS DISTINCT FROM NEW.altitude_m
        OR OLD.vertical_accuracy_m IS DISTINCT FROM NEW.vertical_accuracy_m
        OR OLD.fixed_at IS DISTINCT FROM NEW.fixed_at) EXECUTE FUNCTION guard_procedure_subtype();
-- Rejects deleting the `geopositioning_procedures` row of a closed procedure that still exists.
CREATE TRIGGER geopositioning_procedures_delete_guard BEFORE DELETE ON geopositioning_procedures
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_subtype();

-- Writes a procedure's new status into its `geopositioning_procedures` row, whose deferred
-- foreign key holds it equal to the procedure at commit.
CREATE FUNCTION copy_geopositioning_procedures_status() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    UPDATE public.geopositioning_procedures SET status_id = NEW.status_id WHERE namespace_id = NEW.namespace_id AND id = NEW.id;
    RETURN NULL;
END;
$$;
REVOKE ALL ON geopositioning_procedures FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT UPDATE (status_id) ON geopositioning_procedures TO aps_writer;
ALTER FUNCTION copy_geopositioning_procedures_status() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION copy_geopositioning_procedures_status() FROM PUBLIC;
-- Copies a changed procedure status into its `geopositioning_procedures` row.
CREATE TRIGGER procedures_status_copy_geopositioning_procedures AFTER UPDATE OF status_id ON procedures
    FOR EACH ROW WHEN (OLD.status_id IS DISTINCT FROM NEW.status_id) EXECUTE FUNCTION copy_geopositioning_procedures_status();

-- Rejects at commit a procedure without the `geopositioning_procedures` row its table requires.
CREATE FUNCTION require_geopositioning_procedures_row() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    row_namespace_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.namespace_id ELSE NEW.namespace_id END;
    row_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.id ELSE NEW.id END;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.procedures root
        JOIN public.table_name_ancestors path ON path.descendant_table_name_id = root.table_name_id
        WHERE root.namespace_id = row_namespace_id AND root.id = row_id AND path.ancestor_table_name_id = 'geopositioning_procedures'::public.table_kind
    ) AND NOT EXISTS (SELECT 1 FROM public.geopositioning_procedures row WHERE row.namespace_id = row_namespace_id AND row.id = row_id) THEN
        RAISE EXCEPTION '% names a table extending % but has no row there', row_id, 'geopositioning_procedures'
            USING ERRCODE = 'foreign_key_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_geopositioning_procedures_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_geopositioning_procedures_row() FROM PUBLIC;
-- Requires the `geopositioning_procedures` row of a procedure inserted with that table name.
CREATE CONSTRAINT TRIGGER geopositioning_procedures_row AFTER INSERT ON procedures
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'geopositioning_procedures')
    EXECUTE FUNCTION require_geopositioning_procedures_row();
-- Keeps a procedure from losing its `geopositioning_procedures` row.
CREATE CONSTRAINT TRIGGER geopositioning_procedures_kept AFTER DELETE ON geopositioning_procedures
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_geopositioning_procedures_row();

-- Copies its procedure's status into a new `geopositioning_procedures` row.
CREATE FUNCTION initialize_geopositioning_procedures_status() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    parent_status TEXT;
BEGIN
    SELECT procedure.status_id INTO parent_status
    FROM public.procedures procedure
    WHERE procedure.namespace_id = NEW.namespace_id AND procedure.id = NEW.id
        AND procedure.procedure_template_namespace_id = NEW.geopositioning_procedure_template_namespace_id AND procedure.procedure_template_id = NEW.geopositioning_procedure_template_id
        AND procedure.organization_namespace_id = NEW.organization_namespace_id AND procedure.organization_id = NEW.organization_id;
    IF FOUND THEN
        NEW.status_id := parent_status;
    END IF;
    RETURN NEW;
END;
$$;
ALTER FUNCTION initialize_geopositioning_procedures_status() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION initialize_geopositioning_procedures_status() FROM PUBLIC;
-- Gives a new `geopositioning_procedures` row the status of its procedure.
CREATE TRIGGER geopositioning_procedures_status_initialize BEFORE INSERT ON geopositioning_procedures
    FOR EACH ROW EXECUTE FUNCTION initialize_geopositioning_procedures_status();

GRANT SELECT, INSERT (namespace_id, id, organization_namespace_id, organization_id, geopositioning_procedure_template_namespace_id, geopositioning_procedure_template_id, geopositioning_procedure_template_organization_namespace_id, geopositioning_procedure_template_organization_id, location, method_id, horizontal_accuracy_m, altitude_m, vertical_accuracy_m, fixed_at, archived, geopositioning_procedure_template_archived),
    UPDATE (location, method_id, horizontal_accuracy_m, altitude_m, vertical_accuracy_m, fixed_at) ON geopositioning_procedures TO authenticated, bot_installation, delegated;
ALTER TABLE geopositioning_procedures ENABLE ROW LEVEL SECURITY;
ALTER TABLE geopositioning_procedures FORCE ROW LEVEL SECURITY;
CREATE POLICY geopositioning_procedures_select ON geopositioning_procedures FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY geopositioning_procedures_insert ON geopositioning_procedures FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace()) AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))) AND ((geopositioning_procedure_template_organization_namespace_id, geopositioning_procedure_template_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (geopositioning_procedure_template_namespace_id, geopositioning_procedure_template_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY geopositioning_procedures_update ON geopositioning_procedures FOR UPDATE TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))))
    WITH CHECK (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY geopositioning_procedures_archived_insert ON geopositioning_procedures AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived AND NOT geopositioning_procedure_template_archived);
CREATE POLICY geopositioning_procedures_archived_update ON geopositioning_procedures AS RESTRICTIVE FOR UPDATE TO authenticated, bot_installation, delegated
    USING (NOT archived) WITH CHECK (NOT archived);
CREATE POLICY geopositioning_procedures_blocked_select ON geopositioning_procedures AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY geopositioning_procedures_blocked_insert ON geopositioning_procedures AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY geopositioning_procedures_blocked_update ON geopositioning_procedures AS RESTRICTIVE FOR UPDATE TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())))
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

-- Records every change in connetto's `audit_events`.
CREATE TRIGGER geopositioning_procedure_templates_audit AFTER INSERT OR DELETE ON geopositioning_procedure_templates
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `geopositioning_procedure_templates` row in connetto's `audit_events`.
CREATE TRIGGER geopositioning_procedure_templates_update_audit AFTER UPDATE ON geopositioning_procedure_templates
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every new or deleted `geopositioning_procedures` row in connetto's `audit_events`.
CREATE TRIGGER geopositioning_procedures_audit AFTER INSERT OR DELETE ON geopositioning_procedures
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `geopositioning_procedures` row in connetto's `audit_events`.
CREATE TRIGGER geopositioning_procedures_update_audit AFTER UPDATE ON geopositioning_procedures
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
