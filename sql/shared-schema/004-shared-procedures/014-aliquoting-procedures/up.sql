-- Migration: 014-aliquoting-procedures
-- Purpose: Typed aliquoting slots and execution records.
-- APS placement
-- `resources` of kind `'ownable'`
-- +-- procedure_templates -- aliquoting_procedure_templates
-- +-- procedures -- aliquoting_procedures
-- Slot | Role | Meaning
-- `aliquoted_from` | `input` | The source retains the remaining material.
-- `aliquoted_into` | `input` | The destination container survives transfer.
-- `aliquot` | `produced` | The procedure creates the sample.
-- `aliquoted_with` | `instrument` | The device measures and transfers the aliquot.
-- `source_sample` | `input` | The sample supplies the transferred material.

CREATE TABLE aliquoting_procedure_templates (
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
    aliquoted_from_slot_namespace_id UUID NOT NULL,
    aliquoted_from_slot_id UUID NOT NULL,
    aliquoted_from_model_namespace_id UUID NOT NULL,
    aliquoted_from_model_id UUID NOT NULL,
    aliquoted_from_model_organization_namespace_id UUID NOT NULL,
    aliquoted_from_model_organization_id UUID NOT NULL,
    FOREIGN KEY (aliquoted_from_model_namespace_id, aliquoted_from_model_id, aliquoted_from_model_organization_namespace_id, aliquoted_from_model_organization_id) REFERENCES volumetric_container_models (namespace_id, id, organization_namespace_id, organization_id),
    aliquoted_from_slot_role_id TEXT GENERATED ALWAYS AS ('input') STORED NOT NULL,
    aliquoted_into_slot_namespace_id UUID NOT NULL,
    aliquoted_into_slot_id UUID NOT NULL,
    aliquoted_into_model_namespace_id UUID NOT NULL,
    aliquoted_into_model_id UUID NOT NULL,
    aliquoted_into_model_organization_namespace_id UUID NOT NULL,
    aliquoted_into_model_organization_id UUID NOT NULL,
    FOREIGN KEY (aliquoted_into_model_namespace_id, aliquoted_into_model_id, aliquoted_into_model_organization_namespace_id, aliquoted_into_model_organization_id) REFERENCES volumetric_container_models (namespace_id, id, organization_namespace_id, organization_id),
    aliquoted_into_slot_role_id TEXT GENERATED ALWAYS AS ('input') STORED NOT NULL,
    aliquot_slot_namespace_id UUID NOT NULL,
    aliquot_slot_id UUID NOT NULL,
    aliquot_model_namespace_id UUID NOT NULL,
    aliquot_model_id UUID NOT NULL,
    aliquot_model_organization_namespace_id UUID NOT NULL,
    aliquot_model_organization_id UUID NOT NULL,
    FOREIGN KEY (aliquot_model_namespace_id, aliquot_model_id, aliquot_model_organization_namespace_id, aliquot_model_organization_id) REFERENCES sample_models (namespace_id, id, organization_namespace_id, organization_id),
    aliquot_slot_role_id TEXT GENERATED ALWAYS AS ('produced') STORED NOT NULL,
    aliquoted_with_slot_namespace_id UUID NOT NULL,
    aliquoted_with_slot_id UUID NOT NULL,
    aliquoted_with_model_namespace_id UUID NOT NULL,
    aliquoted_with_model_id UUID NOT NULL,
    aliquoted_with_model_organization_namespace_id UUID NOT NULL,
    aliquoted_with_model_organization_id UUID NOT NULL,
    FOREIGN KEY (aliquoted_with_model_namespace_id, aliquoted_with_model_id, aliquoted_with_model_organization_namespace_id, aliquoted_with_model_organization_id) REFERENCES volume_measuring_device_models (namespace_id, id, organization_namespace_id, organization_id),
    aliquoted_with_slot_role_id TEXT GENERATED ALWAYS AS ('instrument') STORED NOT NULL,
    volume_l DOUBLE PRECISION NOT NULL CHECK (volume_l > 0.0 AND volume_l < 'Infinity'::double precision),
    volume_l_tolerance_percentage DOUBLE PRECISION NOT NULL DEFAULT 5.0
        CHECK (volume_l_tolerance_percentage > 0.0 AND volume_l_tolerance_percentage <= 100.0),
    CHECK ((aliquoted_from_slot_namespace_id, aliquoted_from_slot_id) <> (aliquoted_into_slot_namespace_id, aliquoted_into_slot_id)),
    FOREIGN KEY (source_sample_slot_namespace_id, source_sample_slot_id, namespace_id, id, source_sample_model_namespace_id, source_sample_model_id, source_sample_slot_role_id, organization_namespace_id, organization_id)
        REFERENCES procedure_template_slots (namespace_id, id, procedure_template_namespace_id, procedure_template_id, asset_model_namespace_id, asset_model_id, role_id, organization_namespace_id, organization_id) ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (aliquoted_from_slot_namespace_id, aliquoted_from_slot_id, namespace_id, id, aliquoted_from_model_namespace_id, aliquoted_from_model_id, aliquoted_from_slot_role_id, organization_namespace_id, organization_id)
        REFERENCES procedure_template_slots (namespace_id, id, procedure_template_namespace_id, procedure_template_id, asset_model_namespace_id, asset_model_id, role_id, organization_namespace_id, organization_id) ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (aliquoted_into_slot_namespace_id, aliquoted_into_slot_id, namespace_id, id, aliquoted_into_model_namespace_id, aliquoted_into_model_id, aliquoted_into_slot_role_id, organization_namespace_id, organization_id)
        REFERENCES procedure_template_slots (namespace_id, id, procedure_template_namespace_id, procedure_template_id, asset_model_namespace_id, asset_model_id, role_id, organization_namespace_id, organization_id) ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (aliquoted_with_slot_namespace_id, aliquoted_with_slot_id, namespace_id, id, aliquoted_with_model_namespace_id, aliquoted_with_model_id, aliquoted_with_slot_role_id, organization_namespace_id, organization_id)
        REFERENCES procedure_template_slots (namespace_id, id, procedure_template_namespace_id, procedure_template_id, asset_model_namespace_id, asset_model_id, role_id, organization_namespace_id, organization_id) ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (aliquot_slot_namespace_id, aliquot_slot_id, namespace_id, id, aliquot_model_namespace_id, aliquot_model_id, aliquot_slot_role_id, organization_namespace_id, organization_id)
        REFERENCES procedure_template_slots (namespace_id, id, procedure_template_namespace_id, procedure_template_id, asset_model_namespace_id, asset_model_id, role_id, organization_namespace_id, organization_id) ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (aliquot_slot_namespace_id, aliquot_slot_id, namespace_id, id, aliquoted_into_slot_namespace_id, aliquoted_into_slot_id, organization_namespace_id, organization_id)
        REFERENCES procedure_template_slots (namespace_id, id, procedure_template_namespace_id, procedure_template_id, placed_into_slot_namespace_id, placed_into_slot_id, organization_namespace_id, organization_id) ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED,
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    aliquoted_from_model_archived BOOLEAN NOT NULL DEFAULT FALSE,
    aliquoted_into_model_archived BOOLEAN NOT NULL DEFAULT FALSE,
    aliquot_model_archived BOOLEAN NOT NULL DEFAULT FALSE,
    aliquoted_with_model_archived BOOLEAN NOT NULL DEFAULT FALSE,
    source_sample_model_archived BOOLEAN NOT NULL DEFAULT FALSE,
    UNIQUE (namespace_id, id, organization_namespace_id, organization_id),
    UNIQUE (namespace_id, id, archived, organization_namespace_id, organization_id),
    FOREIGN KEY (aliquoted_from_model_namespace_id, aliquoted_from_model_id, aliquoted_from_model_archived, aliquoted_from_model_organization_namespace_id, aliquoted_from_model_organization_id) REFERENCES volumetric_container_models (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (aliquoted_into_model_namespace_id, aliquoted_into_model_id, aliquoted_into_model_archived, aliquoted_into_model_organization_namespace_id, aliquoted_into_model_organization_id) REFERENCES volumetric_container_models (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (aliquot_model_namespace_id, aliquot_model_id, aliquot_model_archived, aliquot_model_organization_namespace_id, aliquot_model_organization_id) REFERENCES sample_models (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (aliquoted_with_model_namespace_id, aliquoted_with_model_id, aliquoted_with_model_archived, aliquoted_with_model_organization_namespace_id, aliquoted_with_model_organization_id) REFERENCES volume_measuring_device_models (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (source_sample_model_namespace_id, source_sample_model_id, source_sample_model_archived, source_sample_model_organization_namespace_id, source_sample_model_organization_id) REFERENCES sample_models (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (organization_namespace_id, organization_id, namespace_id, id, archived) REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE aliquoting_procedure_templates IS 'Typed slots and parameters for aliquoting.';
COMMENT ON COLUMN aliquoting_procedure_templates.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN aliquoting_procedure_templates.id IS 'Identity shared with the parent template.';
COMMENT ON COLUMN aliquoting_procedure_templates.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN aliquoting_procedure_templates.organization_id IS 'Organization containing the parent resource.';
COMMENT ON COLUMN aliquoting_procedure_templates.source_sample_slot_namespace_id IS 'Namespace of `source_sample_slot_id`.';
COMMENT ON COLUMN aliquoting_procedure_templates.source_sample_slot_id IS 'Slot declaring the source sample.';
COMMENT ON COLUMN aliquoting_procedure_templates.source_sample_model_namespace_id IS 'Namespace of `source_sample_model_id`.';
COMMENT ON COLUMN aliquoting_procedure_templates.source_sample_model_id IS 'Admissible model for the source sample.';
COMMENT ON COLUMN aliquoting_procedure_templates.source_sample_model_organization_namespace_id IS 'Namespace of `source_sample_model_organization_id`.';
COMMENT ON COLUMN aliquoting_procedure_templates.source_sample_model_organization_id IS 'connetto organization owning the row named by `source_sample_model_id`.';
COMMENT ON COLUMN aliquoting_procedure_templates.source_sample_slot_role_id IS 'Required role of the source sample.';
COMMENT ON COLUMN aliquoting_procedure_templates.aliquoted_from_slot_namespace_id IS 'Namespace of `aliquoted_from_slot_id`.';
COMMENT ON COLUMN aliquoting_procedure_templates.aliquoted_from_slot_id IS 'Slot declaring the `aliquoted_from` assets.';
COMMENT ON COLUMN aliquoting_procedure_templates.aliquoted_from_model_namespace_id IS 'Namespace of `aliquoted_from_model_id`.';
COMMENT ON COLUMN aliquoting_procedure_templates.aliquoted_from_model_id IS 'Admissible model for the `aliquoted_from` slot.';
COMMENT ON COLUMN aliquoting_procedure_templates.aliquoted_from_model_organization_namespace_id IS 'Namespace of `aliquoted_from_model_organization_id`.';
COMMENT ON COLUMN aliquoting_procedure_templates.aliquoted_from_model_organization_id IS 'connetto organization owning the row named by `aliquoted_from_model_id`.';
COMMENT ON COLUMN aliquoting_procedure_templates.aliquoted_from_slot_role_id IS 'Required role of the `aliquoted_from` slot.';
COMMENT ON COLUMN aliquoting_procedure_templates.aliquoted_into_slot_namespace_id IS 'Namespace of `aliquoted_into_slot_id`.';
COMMENT ON COLUMN aliquoting_procedure_templates.aliquoted_into_slot_id IS 'Slot declaring the `aliquoted_into` assets.';
COMMENT ON COLUMN aliquoting_procedure_templates.aliquoted_into_model_namespace_id IS 'Namespace of `aliquoted_into_model_id`.';
COMMENT ON COLUMN aliquoting_procedure_templates.aliquoted_into_model_id IS 'Admissible model for the `aliquoted_into` slot.';
COMMENT ON COLUMN aliquoting_procedure_templates.aliquoted_into_model_organization_namespace_id IS 'Namespace of `aliquoted_into_model_organization_id`.';
COMMENT ON COLUMN aliquoting_procedure_templates.aliquoted_into_model_organization_id IS 'connetto organization owning the row named by `aliquoted_into_model_id`.';
COMMENT ON COLUMN aliquoting_procedure_templates.aliquoted_into_slot_role_id IS 'Required role of the `aliquoted_into` slot.';
COMMENT ON COLUMN aliquoting_procedure_templates.aliquot_slot_namespace_id IS 'Namespace of `aliquot_slot_id`.';
COMMENT ON COLUMN aliquoting_procedure_templates.aliquot_slot_id IS 'Slot declaring the produced `aliquot` sample.';
COMMENT ON COLUMN aliquoting_procedure_templates.aliquot_model_namespace_id IS 'Namespace of `aliquot_model_id`.';
COMMENT ON COLUMN aliquoting_procedure_templates.aliquot_model_id IS 'Admissible model for the `aliquot` sample.';
COMMENT ON COLUMN aliquoting_procedure_templates.aliquot_model_organization_namespace_id IS 'Namespace of `aliquot_model_organization_id`.';
COMMENT ON COLUMN aliquoting_procedure_templates.aliquot_model_organization_id IS 'connetto organization owning the row named by `aliquot_model_id`.';
COMMENT ON COLUMN aliquoting_procedure_templates.aliquot_slot_role_id IS 'Required role of the `aliquot` slot.';
COMMENT ON COLUMN aliquoting_procedure_templates.aliquoted_with_slot_namespace_id IS 'Namespace of `aliquoted_with_slot_id`.';
COMMENT ON COLUMN aliquoting_procedure_templates.aliquoted_with_slot_id IS 'Slot declaring the `aliquoted_with` assets.';
COMMENT ON COLUMN aliquoting_procedure_templates.aliquoted_with_model_namespace_id IS 'Namespace of `aliquoted_with_model_id`.';
COMMENT ON COLUMN aliquoting_procedure_templates.aliquoted_with_model_id IS 'Admissible model for the `aliquoted_with` slot.';
COMMENT ON COLUMN aliquoting_procedure_templates.aliquoted_with_model_organization_namespace_id IS 'Namespace of `aliquoted_with_model_organization_id`.';
COMMENT ON COLUMN aliquoting_procedure_templates.aliquoted_with_model_organization_id IS 'connetto organization owning the row named by `aliquoted_with_model_id`.';
COMMENT ON COLUMN aliquoting_procedure_templates.aliquoted_with_slot_role_id IS 'Required role of the `aliquoted_with` slot.';
COMMENT ON COLUMN aliquoting_procedure_templates.volume_l IS 'Volume in liters.';
COMMENT ON COLUMN aliquoting_procedure_templates.volume_l_tolerance_percentage IS 'Allowed volume deviation as a percentage of the target.';
COMMENT ON COLUMN aliquoting_procedure_templates.archived IS 'Archive state inherited from this resource.';
COMMENT ON COLUMN aliquoting_procedure_templates.aliquoted_from_model_archived IS 'Archive state of the row named by `aliquoted_from_model_id`.';
COMMENT ON COLUMN aliquoting_procedure_templates.aliquoted_into_model_archived IS 'Archive state of the row named by `aliquoted_into_model_id`.';
COMMENT ON COLUMN aliquoting_procedure_templates.aliquot_model_archived IS 'Archive state of the row named by `aliquot_model_id`.';
COMMENT ON COLUMN aliquoting_procedure_templates.aliquoted_with_model_archived IS 'Archive state of the row named by `aliquoted_with_model_id`.';
COMMENT ON COLUMN aliquoting_procedure_templates.source_sample_model_archived IS 'Archive state of the row named by `source_sample_model_id`.';
-- Supports lookups by `aliquot_model_id` and the foreign key check from `sample_models`.
CREATE INDEX ON aliquoting_procedure_templates (aliquot_model_namespace_id, aliquot_model_id);
-- Supports lookups by `aliquoted_from_model_id` and the foreign key check from `volumetric_container_models`.
CREATE INDEX ON aliquoting_procedure_templates (aliquoted_from_model_namespace_id, aliquoted_from_model_id);
-- Supports lookups by `aliquoted_into_model_id` and the foreign key check from `volumetric_container_models`.
CREATE INDEX ON aliquoting_procedure_templates (aliquoted_into_model_namespace_id, aliquoted_into_model_id);
-- Supports lookups by `aliquoted_with_model_id` and the foreign key check from `volume_measuring_device_models`.
CREATE INDEX ON aliquoting_procedure_templates (aliquoted_with_model_namespace_id, aliquoted_with_model_id);
INSERT INTO table_names (id) VALUES ('aliquoting_procedure_templates');
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'aliquoting_procedure_templates'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id = 'procedure_templates'
    UNION SELECT 'aliquoting_procedure_templates', 'aliquoting_procedure_templates';
-- Rejects a `aliquoting_procedure_templates` row off the path of its template's `table_name_id` or of a template that is not a draft.
CREATE TRIGGER aliquoting_procedure_templates_guard AFTER INSERT ON aliquoting_procedure_templates
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_template_subtype();
-- Rejects a changed `aliquoting_procedure_templates` row of a template that is not a draft.
CREATE TRIGGER aliquoting_procedure_templates_guard_update AFTER UPDATE OF namespace_id, id, source_sample_slot_namespace_id, source_sample_slot_id, source_sample_model_namespace_id, source_sample_model_id, source_sample_slot_role_id, aliquoted_from_slot_namespace_id, aliquoted_from_slot_id, aliquoted_from_model_namespace_id, aliquoted_from_model_id, aliquoted_from_slot_role_id, aliquoted_into_slot_namespace_id, aliquoted_into_slot_id, aliquoted_into_model_namespace_id, aliquoted_into_model_id, aliquoted_into_slot_role_id, aliquot_slot_namespace_id, aliquot_slot_id, aliquot_model_namespace_id, aliquot_model_id, aliquot_slot_role_id, aliquoted_with_slot_namespace_id, aliquoted_with_slot_id, aliquoted_with_model_namespace_id, aliquoted_with_model_id, aliquoted_with_slot_role_id, volume_l, volume_l_tolerance_percentage ON aliquoting_procedure_templates
    FOR EACH ROW WHEN ((OLD.namespace_id, OLD.id) IS DISTINCT FROM (NEW.namespace_id, NEW.id)
        OR (OLD.source_sample_slot_namespace_id, OLD.source_sample_slot_id) IS DISTINCT FROM (NEW.source_sample_slot_namespace_id, NEW.source_sample_slot_id)
        OR (OLD.source_sample_model_namespace_id, OLD.source_sample_model_id) IS DISTINCT FROM (NEW.source_sample_model_namespace_id, NEW.source_sample_model_id)
        OR OLD.source_sample_slot_role_id IS DISTINCT FROM NEW.source_sample_slot_role_id
        OR (OLD.aliquoted_from_slot_namespace_id, OLD.aliquoted_from_slot_id) IS DISTINCT FROM (NEW.aliquoted_from_slot_namespace_id, NEW.aliquoted_from_slot_id)
        OR (OLD.aliquoted_from_model_namespace_id, OLD.aliquoted_from_model_id) IS DISTINCT FROM (NEW.aliquoted_from_model_namespace_id, NEW.aliquoted_from_model_id)
        OR OLD.aliquoted_from_slot_role_id IS DISTINCT FROM NEW.aliquoted_from_slot_role_id
        OR (OLD.aliquoted_into_slot_namespace_id, OLD.aliquoted_into_slot_id) IS DISTINCT FROM (NEW.aliquoted_into_slot_namespace_id, NEW.aliquoted_into_slot_id)
        OR (OLD.aliquoted_into_model_namespace_id, OLD.aliquoted_into_model_id) IS DISTINCT FROM (NEW.aliquoted_into_model_namespace_id, NEW.aliquoted_into_model_id)
        OR OLD.aliquoted_into_slot_role_id IS DISTINCT FROM NEW.aliquoted_into_slot_role_id
        OR (OLD.aliquot_slot_namespace_id, OLD.aliquot_slot_id) IS DISTINCT FROM (NEW.aliquot_slot_namespace_id, NEW.aliquot_slot_id)
        OR (OLD.aliquot_model_namespace_id, OLD.aliquot_model_id) IS DISTINCT FROM (NEW.aliquot_model_namespace_id, NEW.aliquot_model_id)
        OR OLD.aliquot_slot_role_id IS DISTINCT FROM NEW.aliquot_slot_role_id
        OR (OLD.aliquoted_with_slot_namespace_id, OLD.aliquoted_with_slot_id) IS DISTINCT FROM (NEW.aliquoted_with_slot_namespace_id, NEW.aliquoted_with_slot_id)
        OR (OLD.aliquoted_with_model_namespace_id, OLD.aliquoted_with_model_id) IS DISTINCT FROM (NEW.aliquoted_with_model_namespace_id, NEW.aliquoted_with_model_id)
        OR OLD.aliquoted_with_slot_role_id IS DISTINCT FROM NEW.aliquoted_with_slot_role_id
        OR OLD.volume_l IS DISTINCT FROM NEW.volume_l
        OR OLD.volume_l_tolerance_percentage IS DISTINCT FROM NEW.volume_l_tolerance_percentage) EXECUTE FUNCTION guard_procedure_template_subtype();
-- Rejects deleting the `aliquoting_procedure_templates` row of a template that is not a draft.
CREATE TRIGGER aliquoting_procedure_templates_delete_guard BEFORE DELETE ON aliquoting_procedure_templates
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_template_subtype();

-- Rejects at commit a template without the `aliquoting_procedure_templates` row its table requires.
CREATE FUNCTION require_aliquoting_procedure_templates_row() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    row_namespace_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.namespace_id ELSE NEW.namespace_id END;
    row_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.id ELSE NEW.id END;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.procedure_templates root
        JOIN public.table_name_ancestors path ON path.descendant_table_name_id = root.table_name_id
        WHERE (root.namespace_id, root.id) = (row_namespace_id, row_id) AND path.ancestor_table_name_id = 'aliquoting_procedure_templates'::public.table_kind
    ) AND NOT EXISTS (SELECT 1 FROM public.aliquoting_procedure_templates row WHERE (row.namespace_id, row.id) = (row_namespace_id, row_id)) THEN
        RAISE EXCEPTION '% names a table extending % but has no row there', row_id, 'aliquoting_procedure_templates'
            USING ERRCODE = 'foreign_key_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_aliquoting_procedure_templates_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_aliquoting_procedure_templates_row() FROM PUBLIC;
-- Requires the `aliquoting_procedure_templates` row of a template inserted with that table name.
CREATE CONSTRAINT TRIGGER aliquoting_procedure_templates_row AFTER INSERT ON procedure_templates
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'aliquoting_procedure_templates')
    EXECUTE FUNCTION require_aliquoting_procedure_templates_row();
-- Keeps a template from losing its `aliquoting_procedure_templates` row.
CREATE CONSTRAINT TRIGGER aliquoting_procedure_templates_kept AFTER DELETE ON aliquoting_procedure_templates
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_aliquoting_procedure_templates_row();

REVOKE ALL ON aliquoting_procedure_templates FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT, INSERT, UPDATE (volume_l, volume_l_tolerance_percentage) ON aliquoting_procedure_templates TO authenticated, bot_installation, delegated;
ALTER TABLE aliquoting_procedure_templates ENABLE ROW LEVEL SECURITY;
ALTER TABLE aliquoting_procedure_templates FORCE ROW LEVEL SECURITY;
CREATE POLICY aliquoting_procedure_templates_select ON aliquoting_procedure_templates FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY aliquoting_procedure_templates_insert ON aliquoting_procedure_templates FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace()) AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))) AND ((aliquoted_from_model_organization_namespace_id, aliquoted_from_model_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (aliquoted_from_model_namespace_id, aliquoted_from_model_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))) AND ((aliquoted_into_model_organization_namespace_id, aliquoted_into_model_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (aliquoted_into_model_namespace_id, aliquoted_into_model_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))) AND ((aliquot_model_organization_namespace_id, aliquot_model_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (aliquot_model_namespace_id, aliquot_model_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))) AND ((aliquoted_with_model_organization_namespace_id, aliquoted_with_model_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (aliquoted_with_model_namespace_id, aliquoted_with_model_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))) AND ((source_sample_model_organization_namespace_id, source_sample_model_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (source_sample_model_namespace_id, source_sample_model_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY aliquoting_procedure_templates_update ON aliquoting_procedure_templates FOR UPDATE TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))) AND ((aliquoted_into_model_organization_namespace_id, aliquoted_into_model_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (aliquoted_into_model_namespace_id, aliquoted_into_model_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))))
    WITH CHECK (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY aliquoting_procedure_templates_archived_insert ON aliquoting_procedure_templates AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived AND NOT aliquoted_from_model_archived AND NOT aliquoted_into_model_archived AND NOT aliquot_model_archived AND NOT aliquoted_with_model_archived AND NOT source_sample_model_archived);
CREATE POLICY aliquoting_procedure_templates_archived_update ON aliquoting_procedure_templates AS RESTRICTIVE FOR UPDATE TO authenticated, bot_installation, delegated
    USING (NOT archived) WITH CHECK (NOT archived);
CREATE POLICY aliquoting_procedure_templates_blocked_select ON aliquoting_procedure_templates AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY aliquoting_procedure_templates_blocked_insert ON aliquoting_procedure_templates AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY aliquoting_procedure_templates_blocked_update ON aliquoting_procedure_templates AS RESTRICTIVE FOR UPDATE TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())))
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

CREATE TABLE aliquoting_procedures (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    FOREIGN KEY (namespace_id, id) REFERENCES procedures (namespace_id, id) ON DELETE CASCADE,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    aliquoting_procedure_template_namespace_id UUID NOT NULL,
    aliquoting_procedure_template_id UUID NOT NULL,
    aliquoting_procedure_template_organization_namespace_id UUID NOT NULL,
    aliquoting_procedure_template_organization_id UUID NOT NULL,
    FOREIGN KEY (aliquoting_procedure_template_namespace_id, aliquoting_procedure_template_id, aliquoting_procedure_template_organization_namespace_id, aliquoting_procedure_template_organization_id) REFERENCES aliquoting_procedure_templates (namespace_id, id, organization_namespace_id, organization_id),
    status_id TEXT NOT NULL DEFAULT 'planned',
    volume_l DOUBLE PRECISION CHECK (volume_l > 0.0 AND volume_l < 'Infinity'::double precision),
    CHECK (status_id <> 'completed' OR volume_l IS NOT NULL),
    FOREIGN KEY (namespace_id, id, aliquoting_procedure_template_namespace_id, aliquoting_procedure_template_id, status_id, organization_namespace_id, organization_id)
        REFERENCES procedures (namespace_id, id, procedure_template_namespace_id, procedure_template_id, status_id, organization_namespace_id, organization_id) ON DELETE CASCADE
        DEFERRABLE INITIALLY DEFERRED,
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    aliquoting_procedure_template_archived BOOLEAN NOT NULL DEFAULT FALSE,
    FOREIGN KEY (aliquoting_procedure_template_namespace_id, aliquoting_procedure_template_id, aliquoting_procedure_template_archived, aliquoting_procedure_template_organization_namespace_id, aliquoting_procedure_template_organization_id) REFERENCES aliquoting_procedure_templates (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (organization_namespace_id, organization_id, namespace_id, id, archived) REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE aliquoting_procedures IS 'Recorded execution of a aliquoting template.';
COMMENT ON COLUMN aliquoting_procedures.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN aliquoting_procedures.id IS 'Identity shared with the parent procedure.';
COMMENT ON COLUMN aliquoting_procedures.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN aliquoting_procedures.organization_id IS 'Organization containing the parent resource.';
COMMENT ON COLUMN aliquoting_procedures.aliquoting_procedure_template_namespace_id IS 'Namespace of `aliquoting_procedure_template_id`.';
COMMENT ON COLUMN aliquoting_procedures.aliquoting_procedure_template_id IS 'Typed template executed by this procedure.';
COMMENT ON COLUMN aliquoting_procedures.aliquoting_procedure_template_organization_namespace_id IS 'Namespace of `aliquoting_procedure_template_organization_id`.';
COMMENT ON COLUMN aliquoting_procedures.aliquoting_procedure_template_organization_id IS 'connetto organization owning the row named by `aliquoting_procedure_template_id`.';
COMMENT ON COLUMN aliquoting_procedures.status_id IS 'Execution status copied from the parent procedure.';
COMMENT ON COLUMN aliquoting_procedures.volume_l IS 'Measured volume l.';
COMMENT ON COLUMN aliquoting_procedures.archived IS 'Archive state inherited from this resource.';
COMMENT ON COLUMN aliquoting_procedures.aliquoting_procedure_template_archived IS 'Archive state of the row named by `aliquoting_procedure_template_id`.';
-- Supports lookups by `aliquoting_procedure_template_id` and the foreign key check from `aliquoting_procedure_templates`.
CREATE INDEX ON aliquoting_procedures (aliquoting_procedure_template_namespace_id, aliquoting_procedure_template_id);
INSERT INTO table_names (id) VALUES ('aliquoting_procedures');
UPDATE table_names SET instance_table_name_id = 'aliquoting_procedures'
    WHERE id = 'aliquoting_procedure_templates';
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'aliquoting_procedures'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id = 'procedures'
    UNION SELECT 'aliquoting_procedures', 'aliquoting_procedures';
-- Rejects a `aliquoting_procedures` row off the path of its procedure's `table_name_id` or inserted closed.
CREATE TRIGGER aliquoting_procedures_guard AFTER INSERT ON aliquoting_procedures
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_subtype();
-- Rejects a changed `aliquoting_procedures` row of a closed procedure.
CREATE TRIGGER aliquoting_procedures_guard_update AFTER UPDATE OF namespace_id, id, aliquoting_procedure_template_namespace_id, aliquoting_procedure_template_id, status_id, volume_l ON aliquoting_procedures
    FOR EACH ROW WHEN ((OLD.namespace_id, OLD.id) IS DISTINCT FROM (NEW.namespace_id, NEW.id)
        OR (OLD.aliquoting_procedure_template_namespace_id, OLD.aliquoting_procedure_template_id) IS DISTINCT FROM (NEW.aliquoting_procedure_template_namespace_id, NEW.aliquoting_procedure_template_id)
        OR OLD.status_id IS DISTINCT FROM NEW.status_id
        OR OLD.volume_l IS DISTINCT FROM NEW.volume_l) EXECUTE FUNCTION guard_procedure_subtype();
-- Rejects deleting the `aliquoting_procedures` row of a closed procedure that still exists.
CREATE TRIGGER aliquoting_procedures_delete_guard BEFORE DELETE ON aliquoting_procedures
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_subtype();

-- Writes a procedure's new status into its `aliquoting_procedures` row, whose deferred
-- foreign key holds it equal to the procedure at commit.
CREATE FUNCTION copy_aliquoting_procedures_status() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    UPDATE public.aliquoting_procedures SET status_id = NEW.status_id WHERE (namespace_id, id) = (NEW.namespace_id, NEW.id);
    RETURN NULL;
END;
$$;
REVOKE ALL ON aliquoting_procedures FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT UPDATE (status_id) ON aliquoting_procedures TO aps_writer;
ALTER FUNCTION copy_aliquoting_procedures_status() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION copy_aliquoting_procedures_status() FROM PUBLIC;
-- Copies a changed procedure status into its `aliquoting_procedures` row.
CREATE TRIGGER procedures_status_copy_aliquoting_procedures AFTER UPDATE OF status_id ON procedures
    FOR EACH ROW WHEN (OLD.status_id IS DISTINCT FROM NEW.status_id) EXECUTE FUNCTION copy_aliquoting_procedures_status();

-- Rejects at commit a procedure without the `aliquoting_procedures` row its table requires.
CREATE FUNCTION require_aliquoting_procedures_row() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    row_namespace_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.namespace_id ELSE NEW.namespace_id END;
    row_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.id ELSE NEW.id END;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.procedures root
        JOIN public.table_name_ancestors path ON path.descendant_table_name_id = root.table_name_id
        WHERE (root.namespace_id, root.id) = (row_namespace_id, row_id) AND path.ancestor_table_name_id = 'aliquoting_procedures'::public.table_kind
    ) AND NOT EXISTS (SELECT 1 FROM public.aliquoting_procedures row WHERE (row.namespace_id, row.id) = (row_namespace_id, row_id)) THEN
        RAISE EXCEPTION '% names a table extending % but has no row there', row_id, 'aliquoting_procedures'
            USING ERRCODE = 'foreign_key_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_aliquoting_procedures_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_aliquoting_procedures_row() FROM PUBLIC;
-- Requires the `aliquoting_procedures` row of a procedure inserted with that table name.
CREATE CONSTRAINT TRIGGER aliquoting_procedures_row AFTER INSERT ON procedures
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'aliquoting_procedures')
    EXECUTE FUNCTION require_aliquoting_procedures_row();
-- Keeps a procedure from losing its `aliquoting_procedures` row.
CREATE CONSTRAINT TRIGGER aliquoting_procedures_kept AFTER DELETE ON aliquoting_procedures
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_aliquoting_procedures_row();

-- Copies its procedure's status into a new `aliquoting_procedures` row.
CREATE FUNCTION initialize_aliquoting_procedures_status() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    parent_status TEXT;
BEGIN
    SELECT procedure.status_id INTO parent_status
    FROM public.procedures procedure
    WHERE (procedure.namespace_id, procedure.id) = (NEW.namespace_id, NEW.id)
        AND (procedure.procedure_template_namespace_id, procedure.procedure_template_id) = (NEW.aliquoting_procedure_template_namespace_id, NEW.aliquoting_procedure_template_id)
        AND (procedure.organization_namespace_id, procedure.organization_id) = (NEW.organization_namespace_id, NEW.organization_id);
    IF FOUND THEN
        NEW.status_id := parent_status;
    END IF;
    RETURN NEW;
END;
$$;
ALTER FUNCTION initialize_aliquoting_procedures_status() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION initialize_aliquoting_procedures_status() FROM PUBLIC;
-- Gives a new `aliquoting_procedures` row the status of its procedure.
CREATE TRIGGER aliquoting_procedures_status_initialize BEFORE INSERT ON aliquoting_procedures
    FOR EACH ROW EXECUTE FUNCTION initialize_aliquoting_procedures_status();

GRANT SELECT, INSERT (namespace_id, id, organization_namespace_id, organization_id, aliquoting_procedure_template_namespace_id, aliquoting_procedure_template_id, aliquoting_procedure_template_organization_namespace_id, aliquoting_procedure_template_organization_id, volume_l, archived, aliquoting_procedure_template_archived), UPDATE (volume_l) ON aliquoting_procedures TO authenticated, bot_installation, delegated;
ALTER TABLE aliquoting_procedures ENABLE ROW LEVEL SECURITY;
ALTER TABLE aliquoting_procedures FORCE ROW LEVEL SECURITY;
CREATE POLICY aliquoting_procedures_select ON aliquoting_procedures FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY aliquoting_procedures_insert ON aliquoting_procedures FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace()) AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))) AND ((aliquoting_procedure_template_organization_namespace_id, aliquoting_procedure_template_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (aliquoting_procedure_template_namespace_id, aliquoting_procedure_template_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY aliquoting_procedures_archived_insert ON aliquoting_procedures AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived AND NOT aliquoting_procedure_template_archived);
CREATE POLICY aliquoting_procedures_blocked_select ON aliquoting_procedures AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY aliquoting_procedures_blocked_insert ON aliquoting_procedures AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY aliquoting_procedures_blocked_update ON aliquoting_procedures AS RESTRICTIVE FOR UPDATE TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())))
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

-- Records every change in connetto's `audit_events`.
CREATE TRIGGER aliquoting_procedure_templates_audit AFTER INSERT OR DELETE ON aliquoting_procedure_templates
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `aliquoting_procedure_templates` row in connetto's `audit_events`.
CREATE TRIGGER aliquoting_procedure_templates_update_audit AFTER UPDATE ON aliquoting_procedure_templates
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every new or deleted `aliquoting_procedures` row in connetto's `audit_events`.
CREATE TRIGGER aliquoting_procedures_audit AFTER INSERT OR DELETE ON aliquoting_procedures
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `aliquoting_procedures` row in connetto's `audit_events`.
CREATE TRIGGER aliquoting_procedures_update_audit AFTER UPDATE ON aliquoting_procedures
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
CREATE POLICY aliquoting_procedures_update ON aliquoting_procedures FOR UPDATE TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))))
    WITH CHECK (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY aliquoting_procedures_archived_update ON aliquoting_procedures AS RESTRICTIVE FOR UPDATE TO authenticated, bot_installation, delegated
    USING (NOT archived) WITH CHECK (NOT archived);

-- Supports lookups by `source_sample_model_id` and the foreign key check from `sample_models`.
CREATE INDEX ON public.aliquoting_procedure_templates (source_sample_model_namespace_id, source_sample_model_id);
-- Supports lookups by `source_sample_slot_id` and the foreign key check from `procedure_template_slots`.
CREATE INDEX ON public.aliquoting_procedure_templates (source_sample_slot_namespace_id, source_sample_slot_id);

-- Checks the typed slot contract of the aliquoted-into slot after definition edits.
CREATE FUNCTION public.check_aliquoting_slots() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    aliquoted_into_slot_namespace UUID;
    aliquoted_into_slot UUID;
BEGIN
    SELECT template.aliquoted_into_slot_namespace_id, template.aliquoted_into_slot_id INTO aliquoted_into_slot_namespace, aliquoted_into_slot
    FROM public.aliquoting_procedure_templates template
    WHERE (template.namespace_id, template.id) = (NEW.namespace_id, NEW.id);
    PERFORM public.require_single_typed_slot(NEW.namespace_id, NEW.id, aliquoted_into_slot_namespace, aliquoted_into_slot);
    RETURN NULL;
END;
$$;
ALTER FUNCTION public.check_aliquoting_slots() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION public.check_aliquoting_slots() FROM PUBLIC;

-- Checks the aliquoting slot contract after cardinality edits.
CREATE FUNCTION public.check_aliquoting_slot_cardinality() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    aliquoted_into_slot_namespace UUID;
    aliquoted_into_slot UUID;
BEGIN
    SELECT template.aliquoted_into_slot_namespace_id, template.aliquoted_into_slot_id INTO aliquoted_into_slot_namespace, aliquoted_into_slot
    FROM public.aliquoting_procedure_templates template
    WHERE (template.namespace_id, template.id) = (NEW.procedure_template_namespace_id, NEW.procedure_template_id) AND (template.aliquoted_into_slot_namespace_id, template.aliquoted_into_slot_id) = (NEW.namespace_id, NEW.id);
    PERFORM public.require_single_typed_slot(NEW.procedure_template_namespace_id, NEW.procedure_template_id, aliquoted_into_slot_namespace, aliquoted_into_slot);
    RETURN NULL;
END;
$$;
ALTER FUNCTION public.check_aliquoting_slot_cardinality() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION public.check_aliquoting_slot_cardinality() FROM PUBLIC;
GRANT SELECT ON public.aliquoting_procedure_templates TO aps_writer;
-- Requires at commit the destination slot of a written aliquoting template to bind exactly one asset.
CREATE CONSTRAINT TRIGGER aliquoting_template_slots AFTER INSERT OR UPDATE OF namespace_id, id, source_sample_slot_namespace_id, source_sample_slot_id, source_sample_model_namespace_id, source_sample_model_id, source_sample_slot_role_id, aliquoted_from_slot_namespace_id, aliquoted_from_slot_id, aliquoted_from_model_namespace_id, aliquoted_from_model_id, aliquoted_from_slot_role_id, aliquoted_into_slot_namespace_id, aliquoted_into_slot_id, aliquoted_into_model_namespace_id, aliquoted_into_model_id, aliquoted_into_slot_role_id, aliquot_slot_namespace_id, aliquot_slot_id, aliquot_model_namespace_id, aliquot_model_id, aliquot_slot_role_id, aliquoted_with_slot_namespace_id, aliquoted_with_slot_id, aliquoted_with_model_namespace_id, aliquoted_with_model_id, aliquoted_with_slot_role_id, volume_l, volume_l_tolerance_percentage ON public.aliquoting_procedure_templates
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION public.check_aliquoting_slots();
-- Rechecks at commit the single-asset slot of a aliquoting template after a count change.
CREATE CONSTRAINT TRIGGER aliquoting_slot_cardinality AFTER UPDATE OF minimum_count, maximum_count ON public.procedure_template_slots
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW
    WHEN (OLD.minimum_count IS DISTINCT FROM NEW.minimum_count OR OLD.maximum_count IS DISTINCT FROM NEW.maximum_count)
    EXECUTE FUNCTION public.check_aliquoting_slot_cardinality();
