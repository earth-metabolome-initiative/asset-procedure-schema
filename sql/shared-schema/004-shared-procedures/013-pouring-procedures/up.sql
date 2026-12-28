-- Migration: 013-pouring-procedures
-- Purpose: Typed pouring slots and execution records.
-- APS placement
-- `resources` of kind `'ownable'`
-- +-- procedure_templates -- pouring_procedure_templates
-- +-- procedures -- pouring_procedures
-- Slot | Role | Meaning
-- `measured_with` | `instrument` | The device measures the transferred volume.
-- `poured_from` | `input` | The source container survives transfer.
-- `poured_into` | `input` | The destination container survives transfer.
-- `poured_sample` | `produced` | The procedure creates the sample.
-- `source_sample` | `input` | The sample supplies the transferred material.

CREATE TABLE pouring_procedure_templates (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    FOREIGN KEY (namespace_id, id) REFERENCES procedure_templates (namespace_id, id) ON DELETE CASCADE,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    source_sample_slot_namespace_id UUID NOT NULL,
    source_sample_slot_id UUID NOT NULL,
    source_sample_model_namespace_id UUID NOT NULL,
    source_sample_model_id UUID NOT NULL,
    source_sample_model_organization_namespace_id UUID NOT NULL,
    source_sample_model_organization_id UUID NOT NULL,
    FOREIGN KEY (source_sample_model_namespace_id, source_sample_model_id, source_sample_model_organization_namespace_id, source_sample_model_organization_id) REFERENCES sample_models (namespace_id, id, organization_namespace_id, organization_id),
    source_sample_slot_role_id TEXT GENERATED ALWAYS AS ('input') STORED NOT NULL,
    measured_with_slot_namespace_id UUID NOT NULL,
    measured_with_slot_id UUID NOT NULL,
    measured_with_model_namespace_id UUID NOT NULL,
    measured_with_model_id UUID NOT NULL,
    measured_with_model_organization_namespace_id UUID NOT NULL,
    measured_with_model_organization_id UUID NOT NULL,
    FOREIGN KEY (measured_with_model_namespace_id, measured_with_model_id, measured_with_model_organization_namespace_id, measured_with_model_organization_id) REFERENCES volume_measuring_device_models (namespace_id, id, organization_namespace_id, organization_id),
    measured_with_slot_role_id TEXT GENERATED ALWAYS AS ('instrument') STORED NOT NULL,
    poured_from_slot_namespace_id UUID NOT NULL,
    poured_from_slot_id UUID NOT NULL,
    poured_from_model_namespace_id UUID NOT NULL,
    poured_from_model_id UUID NOT NULL,
    poured_from_model_organization_namespace_id UUID NOT NULL,
    poured_from_model_organization_id UUID NOT NULL,
    FOREIGN KEY (poured_from_model_namespace_id, poured_from_model_id, poured_from_model_organization_namespace_id, poured_from_model_organization_id) REFERENCES volumetric_container_models (namespace_id, id, organization_namespace_id, organization_id),
    poured_from_slot_role_id TEXT GENERATED ALWAYS AS ('input') STORED NOT NULL,
    poured_into_slot_namespace_id UUID NOT NULL,
    poured_into_slot_id UUID NOT NULL,
    poured_into_model_namespace_id UUID NOT NULL,
    poured_into_model_id UUID NOT NULL,
    poured_into_model_organization_namespace_id UUID NOT NULL,
    poured_into_model_organization_id UUID NOT NULL,
    FOREIGN KEY (poured_into_model_namespace_id, poured_into_model_id, poured_into_model_organization_namespace_id, poured_into_model_organization_id) REFERENCES volumetric_container_models (namespace_id, id, organization_namespace_id, organization_id),
    poured_into_slot_role_id TEXT GENERATED ALWAYS AS ('input') STORED NOT NULL,
    poured_sample_slot_namespace_id UUID NOT NULL,
    poured_sample_slot_id UUID NOT NULL,
    poured_sample_model_namespace_id UUID NOT NULL,
    poured_sample_model_id UUID NOT NULL,
    poured_sample_model_organization_namespace_id UUID NOT NULL,
    poured_sample_model_organization_id UUID NOT NULL,
    FOREIGN KEY (poured_sample_model_namespace_id, poured_sample_model_id, poured_sample_model_organization_namespace_id, poured_sample_model_organization_id) REFERENCES sample_models (namespace_id, id, organization_namespace_id, organization_id),
    poured_sample_slot_role_id TEXT GENERATED ALWAYS AS ('produced') STORED NOT NULL,
    volume_l DOUBLE PRECISION NOT NULL CHECK (volume_l > 0.0 AND volume_l < 'Infinity'::double precision),
    volume_l_tolerance_percentage DOUBLE PRECISION NOT NULL DEFAULT 5.0
        CHECK (volume_l_tolerance_percentage > 0.0 AND volume_l_tolerance_percentage <= 100.0),
    CHECK ((poured_from_slot_namespace_id, poured_from_slot_id) <> (poured_into_slot_namespace_id, poured_into_slot_id)),
    FOREIGN KEY (source_sample_slot_namespace_id, source_sample_slot_id, namespace_id, id, source_sample_model_namespace_id, source_sample_model_id, source_sample_slot_role_id, organization_namespace_id, organization_id)
        REFERENCES procedure_template_slots (namespace_id, id, procedure_template_namespace_id, procedure_template_id, asset_model_namespace_id, asset_model_id, role_id, organization_namespace_id, organization_id) ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (measured_with_slot_namespace_id, measured_with_slot_id, namespace_id, id, measured_with_model_namespace_id, measured_with_model_id, measured_with_slot_role_id, organization_namespace_id, organization_id)
        REFERENCES procedure_template_slots (namespace_id, id, procedure_template_namespace_id, procedure_template_id, asset_model_namespace_id, asset_model_id, role_id, organization_namespace_id, organization_id) ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (poured_from_slot_namespace_id, poured_from_slot_id, namespace_id, id, poured_from_model_namespace_id, poured_from_model_id, poured_from_slot_role_id, organization_namespace_id, organization_id)
        REFERENCES procedure_template_slots (namespace_id, id, procedure_template_namespace_id, procedure_template_id, asset_model_namespace_id, asset_model_id, role_id, organization_namespace_id, organization_id) ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (poured_into_slot_namespace_id, poured_into_slot_id, namespace_id, id, poured_into_model_namespace_id, poured_into_model_id, poured_into_slot_role_id, organization_namespace_id, organization_id)
        REFERENCES procedure_template_slots (namespace_id, id, procedure_template_namespace_id, procedure_template_id, asset_model_namespace_id, asset_model_id, role_id, organization_namespace_id, organization_id) ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (poured_sample_slot_namespace_id, poured_sample_slot_id, namespace_id, id, poured_sample_model_namespace_id, poured_sample_model_id, poured_sample_slot_role_id, organization_namespace_id, organization_id)
        REFERENCES procedure_template_slots (namespace_id, id, procedure_template_namespace_id, procedure_template_id, asset_model_namespace_id, asset_model_id, role_id, organization_namespace_id, organization_id) ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (poured_sample_slot_namespace_id, poured_sample_slot_id, namespace_id, id, poured_into_slot_namespace_id, poured_into_slot_id, organization_namespace_id, organization_id)
        REFERENCES procedure_template_slots (namespace_id, id, procedure_template_namespace_id, procedure_template_id, placed_into_slot_namespace_id, placed_into_slot_id, organization_namespace_id, organization_id) ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED,
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    measured_with_model_archived BOOLEAN NOT NULL DEFAULT FALSE,
    poured_from_model_archived BOOLEAN NOT NULL DEFAULT FALSE,
    poured_into_model_archived BOOLEAN NOT NULL DEFAULT FALSE,
    poured_sample_model_archived BOOLEAN NOT NULL DEFAULT FALSE,
    source_sample_model_archived BOOLEAN NOT NULL DEFAULT FALSE,
    UNIQUE (namespace_id, id, organization_namespace_id, organization_id),
    UNIQUE (namespace_id, id, archived, organization_namespace_id, organization_id),
    FOREIGN KEY (measured_with_model_namespace_id, measured_with_model_id, measured_with_model_archived, measured_with_model_organization_namespace_id, measured_with_model_organization_id) REFERENCES volume_measuring_device_models (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (poured_from_model_namespace_id, poured_from_model_id, poured_from_model_archived, poured_from_model_organization_namespace_id, poured_from_model_organization_id) REFERENCES volumetric_container_models (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (poured_into_model_namespace_id, poured_into_model_id, poured_into_model_archived, poured_into_model_organization_namespace_id, poured_into_model_organization_id) REFERENCES volumetric_container_models (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (poured_sample_model_namespace_id, poured_sample_model_id, poured_sample_model_archived, poured_sample_model_organization_namespace_id, poured_sample_model_organization_id) REFERENCES sample_models (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (source_sample_model_namespace_id, source_sample_model_id, source_sample_model_archived, source_sample_model_organization_namespace_id, source_sample_model_organization_id) REFERENCES sample_models (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (organization_namespace_id, organization_id, namespace_id, id, archived) REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE pouring_procedure_templates IS 'Typed slots and parameters for pouring.';
COMMENT ON COLUMN pouring_procedure_templates.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN pouring_procedure_templates.id IS 'Identity shared with the parent template.';
COMMENT ON COLUMN pouring_procedure_templates.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN pouring_procedure_templates.organization_id IS 'Organization containing the parent resource.';
COMMENT ON COLUMN pouring_procedure_templates.source_sample_slot_namespace_id IS 'Namespace of `source_sample_slot_id`.';
COMMENT ON COLUMN pouring_procedure_templates.source_sample_slot_id IS 'Slot declaring the source sample.';
COMMENT ON COLUMN pouring_procedure_templates.source_sample_model_namespace_id IS 'Namespace of `source_sample_model_id`.';
COMMENT ON COLUMN pouring_procedure_templates.source_sample_model_id IS 'Admissible model for the source sample.';
COMMENT ON COLUMN pouring_procedure_templates.source_sample_model_organization_namespace_id IS 'Namespace of `source_sample_model_organization_id`.';
COMMENT ON COLUMN pouring_procedure_templates.source_sample_model_organization_id IS 'connetto organization owning the row named by `source_sample_model_id`.';
COMMENT ON COLUMN pouring_procedure_templates.source_sample_slot_role_id IS 'Required role of the source sample.';
COMMENT ON COLUMN pouring_procedure_templates.measured_with_slot_namespace_id IS 'Namespace of `measured_with_slot_id`.';
COMMENT ON COLUMN pouring_procedure_templates.measured_with_slot_id IS 'Slot declaring the `measured_with` assets.';
COMMENT ON COLUMN pouring_procedure_templates.measured_with_model_namespace_id IS 'Namespace of `measured_with_model_id`.';
COMMENT ON COLUMN pouring_procedure_templates.measured_with_model_id IS 'Admissible model for the `measured_with` slot.';
COMMENT ON COLUMN pouring_procedure_templates.measured_with_model_organization_namespace_id IS 'Namespace of `measured_with_model_organization_id`.';
COMMENT ON COLUMN pouring_procedure_templates.measured_with_model_organization_id IS 'connetto organization owning the row named by `measured_with_model_id`.';
COMMENT ON COLUMN pouring_procedure_templates.measured_with_slot_role_id IS 'Required role of the `measured_with` slot.';
COMMENT ON COLUMN pouring_procedure_templates.poured_from_slot_namespace_id IS 'Namespace of `poured_from_slot_id`.';
COMMENT ON COLUMN pouring_procedure_templates.poured_from_slot_id IS 'Slot declaring the `poured_from` assets.';
COMMENT ON COLUMN pouring_procedure_templates.poured_from_model_namespace_id IS 'Namespace of `poured_from_model_id`.';
COMMENT ON COLUMN pouring_procedure_templates.poured_from_model_id IS 'Admissible model for the `poured_from` slot.';
COMMENT ON COLUMN pouring_procedure_templates.poured_from_model_organization_namespace_id IS 'Namespace of `poured_from_model_organization_id`.';
COMMENT ON COLUMN pouring_procedure_templates.poured_from_model_organization_id IS 'connetto organization owning the row named by `poured_from_model_id`.';
COMMENT ON COLUMN pouring_procedure_templates.poured_from_slot_role_id IS 'Required role of the `poured_from` slot.';
COMMENT ON COLUMN pouring_procedure_templates.poured_into_slot_namespace_id IS 'Namespace of `poured_into_slot_id`.';
COMMENT ON COLUMN pouring_procedure_templates.poured_into_slot_id IS 'Slot declaring the `poured_into` assets.';
COMMENT ON COLUMN pouring_procedure_templates.poured_into_model_namespace_id IS 'Namespace of `poured_into_model_id`.';
COMMENT ON COLUMN pouring_procedure_templates.poured_into_model_id IS 'Admissible model for the `poured_into` slot.';
COMMENT ON COLUMN pouring_procedure_templates.poured_into_model_organization_namespace_id IS 'Namespace of `poured_into_model_organization_id`.';
COMMENT ON COLUMN pouring_procedure_templates.poured_into_model_organization_id IS 'connetto organization owning the row named by `poured_into_model_id`.';
COMMENT ON COLUMN pouring_procedure_templates.poured_into_slot_role_id IS 'Required role of the `poured_into` slot.';
COMMENT ON COLUMN pouring_procedure_templates.poured_sample_slot_namespace_id IS 'Namespace of `poured_sample_slot_id`.';
COMMENT ON COLUMN pouring_procedure_templates.poured_sample_slot_id IS 'Slot declaring the produced `poured_sample` sample.';
COMMENT ON COLUMN pouring_procedure_templates.poured_sample_model_namespace_id IS 'Namespace of `poured_sample_model_id`.';
COMMENT ON COLUMN pouring_procedure_templates.poured_sample_model_id IS 'Admissible model for the `poured_sample` sample.';
COMMENT ON COLUMN pouring_procedure_templates.poured_sample_model_organization_namespace_id IS 'Namespace of `poured_sample_model_organization_id`.';
COMMENT ON COLUMN pouring_procedure_templates.poured_sample_model_organization_id IS 'connetto organization owning the row named by `poured_sample_model_id`.';
COMMENT ON COLUMN pouring_procedure_templates.poured_sample_slot_role_id IS 'Required role of the `poured_sample` slot.';
COMMENT ON COLUMN pouring_procedure_templates.volume_l IS 'Volume in liters.';
COMMENT ON COLUMN pouring_procedure_templates.volume_l_tolerance_percentage IS 'Allowed volume deviation as a percentage of the target.';
COMMENT ON COLUMN pouring_procedure_templates.archived IS 'Archive state inherited from this resource.';
COMMENT ON COLUMN pouring_procedure_templates.measured_with_model_archived IS 'Archive state of the row named by `measured_with_model_id`.';
COMMENT ON COLUMN pouring_procedure_templates.poured_from_model_archived IS 'Archive state of the row named by `poured_from_model_id`.';
COMMENT ON COLUMN pouring_procedure_templates.poured_into_model_archived IS 'Archive state of the row named by `poured_into_model_id`.';
COMMENT ON COLUMN pouring_procedure_templates.poured_sample_model_archived IS 'Archive state of the row named by `poured_sample_model_id`.';
COMMENT ON COLUMN pouring_procedure_templates.source_sample_model_archived IS 'Archive state of the row named by `source_sample_model_id`.';
-- Supports lookups by `measured_with_model_id` and the foreign key check from `volume_measuring_device_models`.
CREATE INDEX ON pouring_procedure_templates (measured_with_model_namespace_id, measured_with_model_id);
-- Supports lookups by `poured_from_model_id` and the foreign key check from `volumetric_container_models`.
CREATE INDEX ON pouring_procedure_templates (poured_from_model_namespace_id, poured_from_model_id);
-- Supports lookups by `poured_into_model_id` and the foreign key check from `volumetric_container_models`.
CREATE INDEX ON pouring_procedure_templates (poured_into_model_namespace_id, poured_into_model_id);
-- Supports lookups by `poured_sample_model_id` and the foreign key check from `sample_models`.
CREATE INDEX ON pouring_procedure_templates (poured_sample_model_namespace_id, poured_sample_model_id);
INSERT INTO table_names (id) VALUES ('pouring_procedure_templates');
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'pouring_procedure_templates'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id = 'procedure_templates'
    UNION SELECT 'pouring_procedure_templates', 'pouring_procedure_templates';
-- Rejects a `pouring_procedure_templates` row off the path of its template's `table_name_id` or of a template that is not a draft.
CREATE TRIGGER pouring_procedure_templates_guard AFTER INSERT ON pouring_procedure_templates
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_template_subtype();
-- Rejects a changed `pouring_procedure_templates` row of a template that is not a draft.
CREATE TRIGGER pouring_procedure_templates_guard_update AFTER UPDATE OF namespace_id, id, source_sample_slot_namespace_id, source_sample_slot_id, source_sample_model_namespace_id, source_sample_model_id, source_sample_slot_role_id, measured_with_slot_namespace_id, measured_with_slot_id, measured_with_model_namespace_id, measured_with_model_id, measured_with_slot_role_id, poured_from_slot_namespace_id, poured_from_slot_id, poured_from_model_namespace_id, poured_from_model_id, poured_from_slot_role_id, poured_into_slot_namespace_id, poured_into_slot_id, poured_into_model_namespace_id, poured_into_model_id, poured_into_slot_role_id, poured_sample_slot_namespace_id, poured_sample_slot_id, poured_sample_model_namespace_id, poured_sample_model_id, poured_sample_slot_role_id, volume_l, volume_l_tolerance_percentage ON pouring_procedure_templates
    FOR EACH ROW WHEN ((OLD.namespace_id, OLD.id) IS DISTINCT FROM (NEW.namespace_id, NEW.id)
        OR (OLD.source_sample_slot_namespace_id, OLD.source_sample_slot_id) IS DISTINCT FROM (NEW.source_sample_slot_namespace_id, NEW.source_sample_slot_id)
        OR (OLD.source_sample_model_namespace_id, OLD.source_sample_model_id) IS DISTINCT FROM (NEW.source_sample_model_namespace_id, NEW.source_sample_model_id)
        OR OLD.source_sample_slot_role_id IS DISTINCT FROM NEW.source_sample_slot_role_id
        OR (OLD.measured_with_slot_namespace_id, OLD.measured_with_slot_id) IS DISTINCT FROM (NEW.measured_with_slot_namespace_id, NEW.measured_with_slot_id)
        OR (OLD.measured_with_model_namespace_id, OLD.measured_with_model_id) IS DISTINCT FROM (NEW.measured_with_model_namespace_id, NEW.measured_with_model_id)
        OR OLD.measured_with_slot_role_id IS DISTINCT FROM NEW.measured_with_slot_role_id
        OR (OLD.poured_from_slot_namespace_id, OLD.poured_from_slot_id) IS DISTINCT FROM (NEW.poured_from_slot_namespace_id, NEW.poured_from_slot_id)
        OR (OLD.poured_from_model_namespace_id, OLD.poured_from_model_id) IS DISTINCT FROM (NEW.poured_from_model_namespace_id, NEW.poured_from_model_id)
        OR OLD.poured_from_slot_role_id IS DISTINCT FROM NEW.poured_from_slot_role_id
        OR (OLD.poured_into_slot_namespace_id, OLD.poured_into_slot_id) IS DISTINCT FROM (NEW.poured_into_slot_namespace_id, NEW.poured_into_slot_id)
        OR (OLD.poured_into_model_namespace_id, OLD.poured_into_model_id) IS DISTINCT FROM (NEW.poured_into_model_namespace_id, NEW.poured_into_model_id)
        OR OLD.poured_into_slot_role_id IS DISTINCT FROM NEW.poured_into_slot_role_id
        OR (OLD.poured_sample_slot_namespace_id, OLD.poured_sample_slot_id) IS DISTINCT FROM (NEW.poured_sample_slot_namespace_id, NEW.poured_sample_slot_id)
        OR (OLD.poured_sample_model_namespace_id, OLD.poured_sample_model_id) IS DISTINCT FROM (NEW.poured_sample_model_namespace_id, NEW.poured_sample_model_id)
        OR OLD.poured_sample_slot_role_id IS DISTINCT FROM NEW.poured_sample_slot_role_id
        OR OLD.volume_l IS DISTINCT FROM NEW.volume_l
        OR OLD.volume_l_tolerance_percentage IS DISTINCT FROM NEW.volume_l_tolerance_percentage) EXECUTE FUNCTION guard_procedure_template_subtype();
-- Rejects deleting the `pouring_procedure_templates` row of a template that is not a draft.
CREATE TRIGGER pouring_procedure_templates_delete_guard BEFORE DELETE ON pouring_procedure_templates
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_template_subtype();

-- Rejects at commit a template without the `pouring_procedure_templates` row its table requires.
CREATE FUNCTION require_pouring_procedure_templates_row() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    row_namespace_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.namespace_id ELSE NEW.namespace_id END;
    row_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.id ELSE NEW.id END;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.procedure_templates root
        JOIN public.table_name_ancestors path ON path.descendant_table_name_id = root.table_name_id
        WHERE (root.namespace_id, root.id) = (row_namespace_id, row_id) AND path.ancestor_table_name_id = 'pouring_procedure_templates'::public.table_kind
    ) AND NOT EXISTS (SELECT 1 FROM public.pouring_procedure_templates row WHERE (row.namespace_id, row.id) = (row_namespace_id, row_id)) THEN
        RAISE EXCEPTION '% names a table extending % but has no row there', row_id, 'pouring_procedure_templates'
            USING ERRCODE = 'foreign_key_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_pouring_procedure_templates_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_pouring_procedure_templates_row() FROM PUBLIC;
-- Requires the `pouring_procedure_templates` row of a template inserted with that table name.
CREATE CONSTRAINT TRIGGER pouring_procedure_templates_row AFTER INSERT ON procedure_templates
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'pouring_procedure_templates')
    EXECUTE FUNCTION require_pouring_procedure_templates_row();
-- Keeps a template from losing its `pouring_procedure_templates` row.
CREATE CONSTRAINT TRIGGER pouring_procedure_templates_kept AFTER DELETE ON pouring_procedure_templates
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_pouring_procedure_templates_row();

REVOKE ALL ON pouring_procedure_templates FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT, INSERT, UPDATE (volume_l, volume_l_tolerance_percentage) ON pouring_procedure_templates TO authenticated, bot_installation, delegated;
ALTER TABLE pouring_procedure_templates ENABLE ROW LEVEL SECURITY;
ALTER TABLE pouring_procedure_templates FORCE ROW LEVEL SECURITY;
CREATE POLICY pouring_procedure_templates_select ON pouring_procedure_templates FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY pouring_procedure_templates_insert ON pouring_procedure_templates FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace()) AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))) AND ((measured_with_model_organization_namespace_id, measured_with_model_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (measured_with_model_namespace_id, measured_with_model_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))) AND ((poured_from_model_organization_namespace_id, poured_from_model_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (poured_from_model_namespace_id, poured_from_model_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))) AND ((poured_into_model_organization_namespace_id, poured_into_model_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (poured_into_model_namespace_id, poured_into_model_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))) AND ((poured_sample_model_organization_namespace_id, poured_sample_model_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (poured_sample_model_namespace_id, poured_sample_model_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))) AND ((source_sample_model_organization_namespace_id, source_sample_model_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (source_sample_model_namespace_id, source_sample_model_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY pouring_procedure_templates_update ON pouring_procedure_templates FOR UPDATE TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))) AND ((poured_into_model_organization_namespace_id, poured_into_model_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (poured_into_model_namespace_id, poured_into_model_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))))
    WITH CHECK (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY pouring_procedure_templates_archived_insert ON pouring_procedure_templates AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived AND NOT measured_with_model_archived AND NOT poured_from_model_archived AND NOT poured_into_model_archived AND NOT poured_sample_model_archived AND NOT source_sample_model_archived);
CREATE POLICY pouring_procedure_templates_archived_update ON pouring_procedure_templates AS RESTRICTIVE FOR UPDATE TO authenticated, bot_installation, delegated
    USING (NOT archived) WITH CHECK (NOT archived);
CREATE POLICY pouring_procedure_templates_blocked_select ON pouring_procedure_templates AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY pouring_procedure_templates_blocked_insert ON pouring_procedure_templates AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY pouring_procedure_templates_blocked_update ON pouring_procedure_templates AS RESTRICTIVE FOR UPDATE TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())))
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

CREATE TABLE pouring_procedures (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    FOREIGN KEY (namespace_id, id) REFERENCES procedures (namespace_id, id) ON DELETE CASCADE,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    pouring_procedure_template_namespace_id UUID NOT NULL,
    pouring_procedure_template_id UUID NOT NULL,
    pouring_procedure_template_organization_namespace_id UUID NOT NULL,
    pouring_procedure_template_organization_id UUID NOT NULL,
    FOREIGN KEY (pouring_procedure_template_namespace_id, pouring_procedure_template_id, pouring_procedure_template_organization_namespace_id, pouring_procedure_template_organization_id) REFERENCES pouring_procedure_templates (namespace_id, id, organization_namespace_id, organization_id),
    status_id TEXT NOT NULL DEFAULT 'planned',
    volume_l DOUBLE PRECISION CHECK (volume_l > 0.0 AND volume_l < 'Infinity'::double precision),
    CHECK (status_id <> 'completed' OR volume_l IS NOT NULL),
    FOREIGN KEY (namespace_id, id, pouring_procedure_template_namespace_id, pouring_procedure_template_id, status_id, organization_namespace_id, organization_id)
        REFERENCES procedures (namespace_id, id, procedure_template_namespace_id, procedure_template_id, status_id, organization_namespace_id, organization_id) ON DELETE CASCADE
        DEFERRABLE INITIALLY DEFERRED,
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    pouring_procedure_template_archived BOOLEAN NOT NULL DEFAULT FALSE,
    FOREIGN KEY (pouring_procedure_template_namespace_id, pouring_procedure_template_id, pouring_procedure_template_archived, pouring_procedure_template_organization_namespace_id, pouring_procedure_template_organization_id) REFERENCES pouring_procedure_templates (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (organization_namespace_id, organization_id, namespace_id, id, archived) REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE pouring_procedures IS 'Recorded execution of a pouring template.';
COMMENT ON COLUMN pouring_procedures.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN pouring_procedures.id IS 'Identity shared with the parent procedure.';
COMMENT ON COLUMN pouring_procedures.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN pouring_procedures.organization_id IS 'Organization containing the parent resource.';
COMMENT ON COLUMN pouring_procedures.pouring_procedure_template_namespace_id IS 'Namespace of `pouring_procedure_template_id`.';
COMMENT ON COLUMN pouring_procedures.pouring_procedure_template_id IS 'Typed template executed by this procedure.';
COMMENT ON COLUMN pouring_procedures.pouring_procedure_template_organization_namespace_id IS 'Namespace of `pouring_procedure_template_organization_id`.';
COMMENT ON COLUMN pouring_procedures.pouring_procedure_template_organization_id IS 'connetto organization owning the row named by `pouring_procedure_template_id`.';
COMMENT ON COLUMN pouring_procedures.status_id IS 'Execution status copied from the parent procedure.';
COMMENT ON COLUMN pouring_procedures.volume_l IS 'Measured volume l.';
COMMENT ON COLUMN pouring_procedures.archived IS 'Archive state inherited from this resource.';
COMMENT ON COLUMN pouring_procedures.pouring_procedure_template_archived IS 'Archive state of the row named by `pouring_procedure_template_id`.';
-- Supports lookups by `pouring_procedure_template_id` and the foreign key check from `pouring_procedure_templates`.
CREATE INDEX ON pouring_procedures (pouring_procedure_template_namespace_id, pouring_procedure_template_id);
INSERT INTO table_names (id) VALUES ('pouring_procedures');
UPDATE table_names SET instance_table_name_id = 'pouring_procedures'
    WHERE id = 'pouring_procedure_templates';
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'pouring_procedures'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id = 'procedures'
    UNION SELECT 'pouring_procedures', 'pouring_procedures';
-- Rejects a `pouring_procedures` row off the path of its procedure's `table_name_id` or inserted closed.
CREATE TRIGGER pouring_procedures_guard AFTER INSERT ON pouring_procedures
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_subtype();
-- Rejects a changed `pouring_procedures` row of a closed procedure.
CREATE TRIGGER pouring_procedures_guard_update AFTER UPDATE OF namespace_id, id, pouring_procedure_template_namespace_id, pouring_procedure_template_id, status_id, volume_l ON pouring_procedures
    FOR EACH ROW WHEN ((OLD.namespace_id, OLD.id) IS DISTINCT FROM (NEW.namespace_id, NEW.id)
        OR (OLD.pouring_procedure_template_namespace_id, OLD.pouring_procedure_template_id) IS DISTINCT FROM (NEW.pouring_procedure_template_namespace_id, NEW.pouring_procedure_template_id)
        OR OLD.status_id IS DISTINCT FROM NEW.status_id
        OR OLD.volume_l IS DISTINCT FROM NEW.volume_l) EXECUTE FUNCTION guard_procedure_subtype();
-- Rejects deleting the `pouring_procedures` row of a closed procedure that still exists.
CREATE TRIGGER pouring_procedures_delete_guard BEFORE DELETE ON pouring_procedures
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_subtype();

-- Writes a procedure's new status into its `pouring_procedures` row, whose deferred
-- foreign key holds it equal to the procedure at commit.
CREATE FUNCTION copy_pouring_procedures_status() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    UPDATE public.pouring_procedures SET status_id = NEW.status_id WHERE (namespace_id, id) = (NEW.namespace_id, NEW.id);
    RETURN NULL;
END;
$$;
REVOKE ALL ON pouring_procedures FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT UPDATE (status_id) ON pouring_procedures TO aps_writer;
ALTER FUNCTION copy_pouring_procedures_status() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION copy_pouring_procedures_status() FROM PUBLIC;
-- Copies a changed procedure status into its `pouring_procedures` row.
CREATE TRIGGER procedures_status_copy_pouring_procedures AFTER UPDATE OF status_id ON procedures
    FOR EACH ROW WHEN (OLD.status_id IS DISTINCT FROM NEW.status_id) EXECUTE FUNCTION copy_pouring_procedures_status();

-- Rejects at commit a procedure without the `pouring_procedures` row its table requires.
CREATE FUNCTION require_pouring_procedures_row() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    row_namespace_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.namespace_id ELSE NEW.namespace_id END;
    row_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.id ELSE NEW.id END;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.procedures root
        JOIN public.table_name_ancestors path ON path.descendant_table_name_id = root.table_name_id
        WHERE (root.namespace_id, root.id) = (row_namespace_id, row_id) AND path.ancestor_table_name_id = 'pouring_procedures'::public.table_kind
    ) AND NOT EXISTS (SELECT 1 FROM public.pouring_procedures row WHERE (row.namespace_id, row.id) = (row_namespace_id, row_id)) THEN
        RAISE EXCEPTION '% names a table extending % but has no row there', row_id, 'pouring_procedures'
            USING ERRCODE = 'foreign_key_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_pouring_procedures_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_pouring_procedures_row() FROM PUBLIC;
-- Requires the `pouring_procedures` row of a procedure inserted with that table name.
CREATE CONSTRAINT TRIGGER pouring_procedures_row AFTER INSERT ON procedures
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'pouring_procedures')
    EXECUTE FUNCTION require_pouring_procedures_row();
-- Keeps a procedure from losing its `pouring_procedures` row.
CREATE CONSTRAINT TRIGGER pouring_procedures_kept AFTER DELETE ON pouring_procedures
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_pouring_procedures_row();

-- Copies its procedure's status into a new `pouring_procedures` row.
CREATE FUNCTION initialize_pouring_procedures_status() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    parent_status TEXT;
BEGIN
    SELECT procedure.status_id INTO parent_status
    FROM public.procedures procedure
    WHERE (procedure.namespace_id, procedure.id) = (NEW.namespace_id, NEW.id)
        AND (procedure.procedure_template_namespace_id, procedure.procedure_template_id) = (NEW.pouring_procedure_template_namespace_id, NEW.pouring_procedure_template_id)
        AND (procedure.organization_namespace_id, procedure.organization_id) = (NEW.organization_namespace_id, NEW.organization_id);
    IF FOUND THEN
        NEW.status_id := parent_status;
    END IF;
    RETURN NEW;
END;
$$;
ALTER FUNCTION initialize_pouring_procedures_status() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION initialize_pouring_procedures_status() FROM PUBLIC;
-- Gives a new `pouring_procedures` row the status of its procedure.
CREATE TRIGGER pouring_procedures_status_initialize BEFORE INSERT ON pouring_procedures
    FOR EACH ROW EXECUTE FUNCTION initialize_pouring_procedures_status();

GRANT SELECT, INSERT (namespace_id, id, organization_namespace_id, organization_id, pouring_procedure_template_namespace_id, pouring_procedure_template_id, pouring_procedure_template_organization_namespace_id, pouring_procedure_template_organization_id, volume_l, archived, pouring_procedure_template_archived), UPDATE (volume_l) ON pouring_procedures TO authenticated, bot_installation, delegated;
ALTER TABLE pouring_procedures ENABLE ROW LEVEL SECURITY;
ALTER TABLE pouring_procedures FORCE ROW LEVEL SECURITY;
CREATE POLICY pouring_procedures_select ON pouring_procedures FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY pouring_procedures_insert ON pouring_procedures FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace()) AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))) AND ((pouring_procedure_template_organization_namespace_id, pouring_procedure_template_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (pouring_procedure_template_namespace_id, pouring_procedure_template_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY pouring_procedures_archived_insert ON pouring_procedures AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived AND NOT pouring_procedure_template_archived);
CREATE POLICY pouring_procedures_blocked_select ON pouring_procedures AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY pouring_procedures_blocked_insert ON pouring_procedures AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY pouring_procedures_blocked_update ON pouring_procedures AS RESTRICTIVE FOR UPDATE TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())))
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

-- Records every change in connetto's `audit_events`.
CREATE TRIGGER pouring_procedure_templates_audit AFTER INSERT OR DELETE ON pouring_procedure_templates
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `pouring_procedure_templates` row in connetto's `audit_events`.
CREATE TRIGGER pouring_procedure_templates_update_audit AFTER UPDATE ON pouring_procedure_templates
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every new or deleted `pouring_procedures` row in connetto's `audit_events`.
CREATE TRIGGER pouring_procedures_audit AFTER INSERT OR DELETE ON pouring_procedures
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `pouring_procedures` row in connetto's `audit_events`.
CREATE TRIGGER pouring_procedures_update_audit AFTER UPDATE ON pouring_procedures
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
CREATE POLICY pouring_procedures_update ON pouring_procedures FOR UPDATE TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))))
    WITH CHECK (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY pouring_procedures_archived_update ON pouring_procedures AS RESTRICTIVE FOR UPDATE TO authenticated, bot_installation, delegated
    USING (NOT archived) WITH CHECK (NOT archived);

-- Supports lookups by `source_sample_model_id` and the foreign key check from `sample_models`.
CREATE INDEX ON public.pouring_procedure_templates (source_sample_model_namespace_id, source_sample_model_id);
-- Supports lookups by `source_sample_slot_id` and the foreign key check from `procedure_template_slots`.
CREATE INDEX ON public.pouring_procedure_templates (source_sample_slot_namespace_id, source_sample_slot_id);

-- Checks the typed slot contract of the poured-into slot after definition edits.
CREATE FUNCTION public.check_pouring_slots() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    poured_into_slot_namespace UUID;
    poured_into_slot UUID;
BEGIN
    SELECT template.poured_into_slot_namespace_id, template.poured_into_slot_id INTO poured_into_slot_namespace, poured_into_slot
    FROM public.pouring_procedure_templates template
    WHERE (template.namespace_id, template.id) = (NEW.namespace_id, NEW.id);
    PERFORM public.require_single_typed_slot(NEW.namespace_id, NEW.id, poured_into_slot_namespace, poured_into_slot);
    RETURN NULL;
END;
$$;
ALTER FUNCTION public.check_pouring_slots() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION public.check_pouring_slots() FROM PUBLIC;

-- Checks the pouring slot contract after cardinality edits.
CREATE FUNCTION public.check_pouring_slot_cardinality() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    poured_into_slot_namespace UUID;
    poured_into_slot UUID;
BEGIN
    SELECT template.poured_into_slot_namespace_id, template.poured_into_slot_id INTO poured_into_slot_namespace, poured_into_slot
    FROM public.pouring_procedure_templates template
    WHERE (template.namespace_id, template.id) = (NEW.procedure_template_namespace_id, NEW.procedure_template_id) AND (template.poured_into_slot_namespace_id, template.poured_into_slot_id) = (NEW.namespace_id, NEW.id);
    PERFORM public.require_single_typed_slot(NEW.procedure_template_namespace_id, NEW.procedure_template_id, poured_into_slot_namespace, poured_into_slot);
    RETURN NULL;
END;
$$;
ALTER FUNCTION public.check_pouring_slot_cardinality() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION public.check_pouring_slot_cardinality() FROM PUBLIC;
GRANT SELECT ON public.pouring_procedure_templates TO aps_writer;
-- Requires at commit the destination slot of a written pouring template to bind exactly one asset.
CREATE CONSTRAINT TRIGGER pouring_template_slots AFTER INSERT OR UPDATE OF namespace_id, id, source_sample_slot_namespace_id, source_sample_slot_id, source_sample_model_namespace_id, source_sample_model_id, source_sample_slot_role_id, measured_with_slot_namespace_id, measured_with_slot_id, measured_with_model_namespace_id, measured_with_model_id, measured_with_slot_role_id, poured_from_slot_namespace_id, poured_from_slot_id, poured_from_model_namespace_id, poured_from_model_id, poured_from_slot_role_id, poured_into_slot_namespace_id, poured_into_slot_id, poured_into_model_namespace_id, poured_into_model_id, poured_into_slot_role_id, poured_sample_slot_namespace_id, poured_sample_slot_id, poured_sample_model_namespace_id, poured_sample_model_id, poured_sample_slot_role_id, volume_l, volume_l_tolerance_percentage ON public.pouring_procedure_templates
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION public.check_pouring_slots();
-- Rechecks at commit the single-asset slot of a pouring template after a count change.
CREATE CONSTRAINT TRIGGER pouring_slot_cardinality AFTER UPDATE OF minimum_count, maximum_count ON public.procedure_template_slots
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW
    WHEN (OLD.minimum_count IS DISTINCT FROM NEW.minimum_count OR OLD.maximum_count IS DISTINCT FROM NEW.maximum_count)
    EXECUTE FUNCTION public.check_pouring_slot_cardinality();
