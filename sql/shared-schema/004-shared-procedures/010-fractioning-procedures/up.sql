-- Migration: 010-fractioning-procedures
-- Purpose: Typed fractioning slots and execution records.
-- APS placement
-- `resources` of kind `'ownable'`
-- +-- procedure_templates -- fractioning_procedure_templates
-- +-- procedures -- fractioning_procedures
-- Slot | Role | Meaning
-- `weighed_with` | `instrument` | The balance measures the fraction.
-- `fragment_container` | `input` | The source retains the remaining material.
-- `fragment_placed_into` | `input` | The destination container survives transfer.
-- `fraction` | `produced` | The procedure creates the sample.
-- `source_sample` | `input` | The sample supplies the transferred material.

CREATE TABLE fractioning_procedure_templates (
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
    weighed_with_slot_namespace_id UUID NOT NULL,
    weighed_with_slot_id UUID NOT NULL,
    weighed_with_model_namespace_id UUID NOT NULL,
    weighed_with_model_id UUID NOT NULL,
    weighed_with_model_organization_namespace_id UUID NOT NULL,
    weighed_with_model_organization_id UUID NOT NULL,
    FOREIGN KEY (weighed_with_model_namespace_id, weighed_with_model_id, weighed_with_model_organization_namespace_id, weighed_with_model_organization_id) REFERENCES weighing_device_models (namespace_id, id, organization_namespace_id, organization_id),
    weighed_with_slot_role_id TEXT GENERATED ALWAYS AS ('instrument') STORED NOT NULL,
    fragment_container_slot_namespace_id UUID NOT NULL,
    fragment_container_slot_id UUID NOT NULL,
    fragment_container_model_namespace_id UUID NOT NULL,
    fragment_container_model_id UUID NOT NULL,
    fragment_container_model_organization_namespace_id UUID NOT NULL,
    fragment_container_model_organization_id UUID NOT NULL,
    FOREIGN KEY (fragment_container_model_namespace_id, fragment_container_model_id, fragment_container_model_organization_namespace_id, fragment_container_model_organization_id) REFERENCES volumetric_container_models (namespace_id, id, organization_namespace_id, organization_id),
    fragment_container_slot_role_id TEXT GENERATED ALWAYS AS ('input') STORED NOT NULL,
    fragment_placed_into_slot_namespace_id UUID NOT NULL,
    fragment_placed_into_slot_id UUID NOT NULL,
    fragment_placed_into_model_namespace_id UUID NOT NULL,
    fragment_placed_into_model_id UUID NOT NULL,
    fragment_placed_into_model_organization_namespace_id UUID NOT NULL,
    fragment_placed_into_model_organization_id UUID NOT NULL,
    FOREIGN KEY (fragment_placed_into_model_namespace_id, fragment_placed_into_model_id, fragment_placed_into_model_organization_namespace_id, fragment_placed_into_model_organization_id) REFERENCES volumetric_container_models (namespace_id, id, organization_namespace_id, organization_id),
    fragment_placed_into_slot_role_id TEXT GENERATED ALWAYS AS ('input') STORED NOT NULL,
    fraction_slot_namespace_id UUID NOT NULL,
    fraction_slot_id UUID NOT NULL,
    fraction_model_namespace_id UUID NOT NULL,
    fraction_model_id UUID NOT NULL,
    fraction_model_organization_namespace_id UUID NOT NULL,
    fraction_model_organization_id UUID NOT NULL,
    FOREIGN KEY (fraction_model_namespace_id, fraction_model_id, fraction_model_organization_namespace_id, fraction_model_organization_id) REFERENCES sample_models (namespace_id, id, organization_namespace_id, organization_id),
    fraction_slot_role_id TEXT GENERATED ALWAYS AS ('produced') STORED NOT NULL,
    mass_kg DOUBLE PRECISION NOT NULL CHECK (mass_kg > 0.0 AND mass_kg < 'Infinity'::double precision),
    tolerance_percentage DOUBLE PRECISION NOT NULL CHECK ( tolerance_percentage > 0.0 AND tolerance_percentage <= 100.0 ),
    CHECK ((fragment_container_slot_namespace_id, fragment_container_slot_id) <> (fragment_placed_into_slot_namespace_id, fragment_placed_into_slot_id)),
    FOREIGN KEY (source_sample_slot_namespace_id, source_sample_slot_id, namespace_id, id, source_sample_model_namespace_id, source_sample_model_id, source_sample_slot_role_id, organization_namespace_id, organization_id)
        REFERENCES procedure_template_slots (namespace_id, id, procedure_template_namespace_id, procedure_template_id, asset_model_namespace_id, asset_model_id, role_id, organization_namespace_id, organization_id) ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (weighed_with_slot_namespace_id, weighed_with_slot_id, namespace_id, id, weighed_with_model_namespace_id, weighed_with_model_id, weighed_with_slot_role_id, organization_namespace_id, organization_id)
        REFERENCES procedure_template_slots (namespace_id, id, procedure_template_namespace_id, procedure_template_id, asset_model_namespace_id, asset_model_id, role_id, organization_namespace_id, organization_id) ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (fragment_container_slot_namespace_id, fragment_container_slot_id, namespace_id, id, fragment_container_model_namespace_id, fragment_container_model_id, fragment_container_slot_role_id, organization_namespace_id, organization_id)
        REFERENCES procedure_template_slots (namespace_id, id, procedure_template_namespace_id, procedure_template_id, asset_model_namespace_id, asset_model_id, role_id, organization_namespace_id, organization_id) ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (fragment_placed_into_slot_namespace_id, fragment_placed_into_slot_id, namespace_id, id, fragment_placed_into_model_namespace_id, fragment_placed_into_model_id, fragment_placed_into_slot_role_id, organization_namespace_id, organization_id)
        REFERENCES procedure_template_slots (namespace_id, id, procedure_template_namespace_id, procedure_template_id, asset_model_namespace_id, asset_model_id, role_id, organization_namespace_id, organization_id) ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (fraction_slot_namespace_id, fraction_slot_id, namespace_id, id, fraction_model_namespace_id, fraction_model_id, fraction_slot_role_id, organization_namespace_id, organization_id)
        REFERENCES procedure_template_slots (namespace_id, id, procedure_template_namespace_id, procedure_template_id, asset_model_namespace_id, asset_model_id, role_id, organization_namespace_id, organization_id) ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (fraction_slot_namespace_id, fraction_slot_id, namespace_id, id, fragment_placed_into_slot_namespace_id, fragment_placed_into_slot_id, organization_namespace_id, organization_id)
        REFERENCES procedure_template_slots (namespace_id, id, procedure_template_namespace_id, procedure_template_id, placed_into_slot_namespace_id, placed_into_slot_id, organization_namespace_id, organization_id) ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED,
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    weighed_with_model_archived BOOLEAN NOT NULL DEFAULT FALSE,
    fragment_container_model_archived BOOLEAN NOT NULL DEFAULT FALSE,
    fragment_placed_into_model_archived BOOLEAN NOT NULL DEFAULT FALSE,
    fraction_model_archived BOOLEAN NOT NULL DEFAULT FALSE,
    source_sample_model_archived BOOLEAN NOT NULL DEFAULT FALSE,
    UNIQUE (namespace_id, id, organization_namespace_id, organization_id),
    UNIQUE (namespace_id, id, archived, organization_namespace_id, organization_id),
    FOREIGN KEY (weighed_with_model_namespace_id, weighed_with_model_id, weighed_with_model_archived, weighed_with_model_organization_namespace_id, weighed_with_model_organization_id) REFERENCES weighing_device_models (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (fragment_container_model_namespace_id, fragment_container_model_id, fragment_container_model_archived, fragment_container_model_organization_namespace_id, fragment_container_model_organization_id) REFERENCES volumetric_container_models (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (fragment_placed_into_model_namespace_id, fragment_placed_into_model_id, fragment_placed_into_model_archived, fragment_placed_into_model_organization_namespace_id, fragment_placed_into_model_organization_id) REFERENCES volumetric_container_models (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (fraction_model_namespace_id, fraction_model_id, fraction_model_archived, fraction_model_organization_namespace_id, fraction_model_organization_id) REFERENCES sample_models (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (source_sample_model_namespace_id, source_sample_model_id, source_sample_model_archived, source_sample_model_organization_namespace_id, source_sample_model_organization_id) REFERENCES sample_models (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (organization_namespace_id, organization_id, namespace_id, id, archived) REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE fractioning_procedure_templates IS 'Typed slots and parameters for fractioning.';
COMMENT ON COLUMN fractioning_procedure_templates.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN fractioning_procedure_templates.id IS 'Identity shared with the parent template.';
COMMENT ON COLUMN fractioning_procedure_templates.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN fractioning_procedure_templates.organization_id IS 'Organization containing the parent resource.';
COMMENT ON COLUMN fractioning_procedure_templates.source_sample_slot_namespace_id IS 'Namespace of `source_sample_slot_id`.';
COMMENT ON COLUMN fractioning_procedure_templates.source_sample_slot_id IS 'Slot declaring the source sample.';
COMMENT ON COLUMN fractioning_procedure_templates.source_sample_model_namespace_id IS 'Namespace of `source_sample_model_id`.';
COMMENT ON COLUMN fractioning_procedure_templates.source_sample_model_id IS 'Admissible model for the source sample.';
COMMENT ON COLUMN fractioning_procedure_templates.source_sample_model_organization_namespace_id IS 'Namespace of `source_sample_model_organization_id`.';
COMMENT ON COLUMN fractioning_procedure_templates.source_sample_model_organization_id IS 'connetto organization owning the row named by `source_sample_model_id`.';
COMMENT ON COLUMN fractioning_procedure_templates.source_sample_slot_role_id IS 'Required role of the source sample.';
COMMENT ON COLUMN fractioning_procedure_templates.weighed_with_slot_namespace_id IS 'Namespace of `weighed_with_slot_id`.';
COMMENT ON COLUMN fractioning_procedure_templates.weighed_with_slot_id IS 'Slot declaring the `weighed_with` assets.';
COMMENT ON COLUMN fractioning_procedure_templates.weighed_with_model_namespace_id IS 'Namespace of `weighed_with_model_id`.';
COMMENT ON COLUMN fractioning_procedure_templates.weighed_with_model_id IS 'Admissible model for the `weighed_with` slot.';
COMMENT ON COLUMN fractioning_procedure_templates.weighed_with_model_organization_namespace_id IS 'Namespace of `weighed_with_model_organization_id`.';
COMMENT ON COLUMN fractioning_procedure_templates.weighed_with_model_organization_id IS 'connetto organization owning the row named by `weighed_with_model_id`.';
COMMENT ON COLUMN fractioning_procedure_templates.weighed_with_slot_role_id IS 'Required role of the `weighed_with` slot.';
COMMENT ON COLUMN fractioning_procedure_templates.fragment_container_slot_namespace_id IS 'Namespace of `fragment_container_slot_id`.';
COMMENT ON COLUMN fractioning_procedure_templates.fragment_container_slot_id IS 'Slot declaring the `fragment_container` assets.';
COMMENT ON COLUMN fractioning_procedure_templates.fragment_container_model_namespace_id IS 'Namespace of `fragment_container_model_id`.';
COMMENT ON COLUMN fractioning_procedure_templates.fragment_container_model_id IS 'Admissible model for the `fragment_container` slot.';
COMMENT ON COLUMN fractioning_procedure_templates.fragment_container_model_organization_namespace_id IS 'Namespace of `fragment_container_model_organization_id`.';
COMMENT ON COLUMN fractioning_procedure_templates.fragment_container_model_organization_id IS 'connetto organization owning the row named by `fragment_container_model_id`.';
COMMENT ON COLUMN fractioning_procedure_templates.fragment_container_slot_role_id IS 'Required role of the `fragment_container` slot.';
COMMENT ON COLUMN fractioning_procedure_templates.fragment_placed_into_slot_namespace_id IS 'Namespace of `fragment_placed_into_slot_id`.';
COMMENT ON COLUMN fractioning_procedure_templates.fragment_placed_into_slot_id IS 'Slot declaring the `fragment_placed_into` assets.';
COMMENT ON COLUMN fractioning_procedure_templates.fragment_placed_into_model_namespace_id IS 'Namespace of `fragment_placed_into_model_id`.';
COMMENT ON COLUMN fractioning_procedure_templates.fragment_placed_into_model_id IS 'Admissible model for the `fragment_placed_into` slot.';
COMMENT ON COLUMN fractioning_procedure_templates.fragment_placed_into_model_organization_namespace_id IS 'Namespace of `fragment_placed_into_model_organization_id`.';
COMMENT ON COLUMN fractioning_procedure_templates.fragment_placed_into_model_organization_id IS 'connetto organization owning the row named by `fragment_placed_into_model_id`.';
COMMENT ON COLUMN fractioning_procedure_templates.fragment_placed_into_slot_role_id IS 'Required role of the `fragment_placed_into` slot.';
COMMENT ON COLUMN fractioning_procedure_templates.fraction_slot_namespace_id IS 'Namespace of `fraction_slot_id`.';
COMMENT ON COLUMN fractioning_procedure_templates.fraction_slot_id IS 'Slot declaring the produced `fraction` sample.';
COMMENT ON COLUMN fractioning_procedure_templates.fraction_model_namespace_id IS 'Namespace of `fraction_model_id`.';
COMMENT ON COLUMN fractioning_procedure_templates.fraction_model_id IS 'Admissible model for the `fraction` sample.';
COMMENT ON COLUMN fractioning_procedure_templates.fraction_model_organization_namespace_id IS 'Namespace of `fraction_model_organization_id`.';
COMMENT ON COLUMN fractioning_procedure_templates.fraction_model_organization_id IS 'connetto organization owning the row named by `fraction_model_id`.';
COMMENT ON COLUMN fractioning_procedure_templates.fraction_slot_role_id IS 'Required role of the `fraction` slot.';
COMMENT ON COLUMN fractioning_procedure_templates.mass_kg IS 'Mass in kilograms.';
COMMENT ON COLUMN fractioning_procedure_templates.tolerance_percentage IS 'Allowed mass deviation as a percentage of the target.';
COMMENT ON COLUMN fractioning_procedure_templates.archived IS 'Archive state inherited from this resource.';
COMMENT ON COLUMN fractioning_procedure_templates.weighed_with_model_archived IS 'Archive state of the row named by `weighed_with_model_id`.';
COMMENT ON COLUMN fractioning_procedure_templates.fragment_container_model_archived IS 'Archive state of the row named by `fragment_container_model_id`.';
COMMENT ON COLUMN fractioning_procedure_templates.fragment_placed_into_model_archived IS 'Archive state of the row named by `fragment_placed_into_model_id`.';
COMMENT ON COLUMN fractioning_procedure_templates.fraction_model_archived IS 'Archive state of the row named by `fraction_model_id`.';
COMMENT ON COLUMN fractioning_procedure_templates.source_sample_model_archived IS 'Archive state of the row named by `source_sample_model_id`.';
-- Supports lookups by `fraction_model_id` and the foreign key check from `sample_models`.
CREATE INDEX ON fractioning_procedure_templates (fraction_model_namespace_id, fraction_model_id);
-- Supports lookups by `fragment_container_model_id` and the foreign key check from `volumetric_container_models`.
CREATE INDEX ON fractioning_procedure_templates (fragment_container_model_namespace_id, fragment_container_model_id);
-- Supports lookups by `fragment_placed_into_model_id` and the foreign key check from `volumetric_container_models`.
CREATE INDEX ON fractioning_procedure_templates (fragment_placed_into_model_namespace_id, fragment_placed_into_model_id);
-- Supports lookups by `weighed_with_model_id` and the foreign key check from `weighing_device_models`.
CREATE INDEX ON fractioning_procedure_templates (weighed_with_model_namespace_id, weighed_with_model_id);
INSERT INTO table_names (id) VALUES ('fractioning_procedure_templates');
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'fractioning_procedure_templates'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id = 'procedure_templates'
    UNION SELECT 'fractioning_procedure_templates', 'fractioning_procedure_templates';
-- Rejects a `fractioning_procedure_templates` row off the path of its template's `table_name_id` or of a template that is not a draft.
CREATE TRIGGER fractioning_procedure_templates_guard AFTER INSERT ON fractioning_procedure_templates
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_template_subtype();
-- Rejects a changed `fractioning_procedure_templates` row of a template that is not a draft.
CREATE TRIGGER fractioning_procedure_templates_guard_update AFTER UPDATE OF namespace_id, id, source_sample_slot_namespace_id, source_sample_slot_id, source_sample_model_namespace_id, source_sample_model_id, source_sample_slot_role_id, weighed_with_slot_namespace_id, weighed_with_slot_id, weighed_with_model_namespace_id, weighed_with_model_id, weighed_with_slot_role_id, fragment_container_slot_namespace_id, fragment_container_slot_id, fragment_container_model_namespace_id, fragment_container_model_id, fragment_container_slot_role_id, fragment_placed_into_slot_namespace_id, fragment_placed_into_slot_id, fragment_placed_into_model_namespace_id, fragment_placed_into_model_id, fragment_placed_into_slot_role_id, fraction_slot_namespace_id, fraction_slot_id, fraction_model_namespace_id, fraction_model_id, fraction_slot_role_id, mass_kg, tolerance_percentage ON fractioning_procedure_templates
    FOR EACH ROW WHEN ((OLD.namespace_id, OLD.id) IS DISTINCT FROM (NEW.namespace_id, NEW.id)
        OR (OLD.source_sample_slot_namespace_id, OLD.source_sample_slot_id) IS DISTINCT FROM (NEW.source_sample_slot_namespace_id, NEW.source_sample_slot_id)
        OR (OLD.source_sample_model_namespace_id, OLD.source_sample_model_id) IS DISTINCT FROM (NEW.source_sample_model_namespace_id, NEW.source_sample_model_id)
        OR OLD.source_sample_slot_role_id IS DISTINCT FROM NEW.source_sample_slot_role_id
        OR (OLD.weighed_with_slot_namespace_id, OLD.weighed_with_slot_id) IS DISTINCT FROM (NEW.weighed_with_slot_namespace_id, NEW.weighed_with_slot_id)
        OR (OLD.weighed_with_model_namespace_id, OLD.weighed_with_model_id) IS DISTINCT FROM (NEW.weighed_with_model_namespace_id, NEW.weighed_with_model_id)
        OR OLD.weighed_with_slot_role_id IS DISTINCT FROM NEW.weighed_with_slot_role_id
        OR (OLD.fragment_container_slot_namespace_id, OLD.fragment_container_slot_id) IS DISTINCT FROM (NEW.fragment_container_slot_namespace_id, NEW.fragment_container_slot_id)
        OR (OLD.fragment_container_model_namespace_id, OLD.fragment_container_model_id) IS DISTINCT FROM (NEW.fragment_container_model_namespace_id, NEW.fragment_container_model_id)
        OR OLD.fragment_container_slot_role_id IS DISTINCT FROM NEW.fragment_container_slot_role_id
        OR (OLD.fragment_placed_into_slot_namespace_id, OLD.fragment_placed_into_slot_id) IS DISTINCT FROM (NEW.fragment_placed_into_slot_namespace_id, NEW.fragment_placed_into_slot_id)
        OR (OLD.fragment_placed_into_model_namespace_id, OLD.fragment_placed_into_model_id) IS DISTINCT FROM (NEW.fragment_placed_into_model_namespace_id, NEW.fragment_placed_into_model_id)
        OR OLD.fragment_placed_into_slot_role_id IS DISTINCT FROM NEW.fragment_placed_into_slot_role_id
        OR (OLD.fraction_slot_namespace_id, OLD.fraction_slot_id) IS DISTINCT FROM (NEW.fraction_slot_namespace_id, NEW.fraction_slot_id)
        OR (OLD.fraction_model_namespace_id, OLD.fraction_model_id) IS DISTINCT FROM (NEW.fraction_model_namespace_id, NEW.fraction_model_id)
        OR OLD.fraction_slot_role_id IS DISTINCT FROM NEW.fraction_slot_role_id
        OR OLD.mass_kg IS DISTINCT FROM NEW.mass_kg
        OR OLD.tolerance_percentage IS DISTINCT FROM NEW.tolerance_percentage) EXECUTE FUNCTION guard_procedure_template_subtype();
-- Rejects deleting the `fractioning_procedure_templates` row of a template that is not a draft.
CREATE TRIGGER fractioning_procedure_templates_delete_guard BEFORE DELETE ON fractioning_procedure_templates
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_template_subtype();

-- Rejects at commit a template without the `fractioning_procedure_templates` row its table requires.
CREATE FUNCTION require_fractioning_procedure_templates_row() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    row_namespace_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.namespace_id ELSE NEW.namespace_id END;
    row_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.id ELSE NEW.id END;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.procedure_templates root
        JOIN public.table_name_ancestors path ON path.descendant_table_name_id = root.table_name_id
        WHERE (root.namespace_id, root.id) = (row_namespace_id, row_id) AND path.ancestor_table_name_id = 'fractioning_procedure_templates'::public.table_kind
    ) AND NOT EXISTS (SELECT 1 FROM public.fractioning_procedure_templates row WHERE (row.namespace_id, row.id) = (row_namespace_id, row_id)) THEN
        RAISE EXCEPTION '% names a table extending % but has no row there', row_id, 'fractioning_procedure_templates'
            USING ERRCODE = 'foreign_key_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_fractioning_procedure_templates_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_fractioning_procedure_templates_row() FROM PUBLIC;
-- Requires the `fractioning_procedure_templates` row of a template inserted with that table name.
CREATE CONSTRAINT TRIGGER fractioning_procedure_templates_row AFTER INSERT ON procedure_templates
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'fractioning_procedure_templates')
    EXECUTE FUNCTION require_fractioning_procedure_templates_row();
-- Keeps a template from losing its `fractioning_procedure_templates` row.
CREATE CONSTRAINT TRIGGER fractioning_procedure_templates_kept AFTER DELETE ON fractioning_procedure_templates
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_fractioning_procedure_templates_row();

REVOKE ALL ON fractioning_procedure_templates FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT, INSERT, UPDATE (mass_kg, tolerance_percentage) ON fractioning_procedure_templates TO authenticated, bot_installation, delegated;
ALTER TABLE fractioning_procedure_templates ENABLE ROW LEVEL SECURITY;
ALTER TABLE fractioning_procedure_templates FORCE ROW LEVEL SECURITY;
CREATE POLICY fractioning_procedure_templates_select ON fractioning_procedure_templates FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY fractioning_procedure_templates_insert ON fractioning_procedure_templates FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace()) AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))) AND ((weighed_with_model_organization_namespace_id, weighed_with_model_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (weighed_with_model_namespace_id, weighed_with_model_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))) AND ((fragment_container_model_organization_namespace_id, fragment_container_model_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (fragment_container_model_namespace_id, fragment_container_model_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))) AND ((fragment_placed_into_model_organization_namespace_id, fragment_placed_into_model_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (fragment_placed_into_model_namespace_id, fragment_placed_into_model_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))) AND ((fraction_model_organization_namespace_id, fraction_model_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (fraction_model_namespace_id, fraction_model_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))) AND ((source_sample_model_organization_namespace_id, source_sample_model_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (source_sample_model_namespace_id, source_sample_model_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY fractioning_procedure_templates_update ON fractioning_procedure_templates FOR UPDATE TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))))
    WITH CHECK (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY fractioning_procedure_templates_archived_insert ON fractioning_procedure_templates AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived AND NOT weighed_with_model_archived AND NOT fragment_container_model_archived AND NOT fragment_placed_into_model_archived AND NOT fraction_model_archived AND NOT source_sample_model_archived);
CREATE POLICY fractioning_procedure_templates_archived_update ON fractioning_procedure_templates AS RESTRICTIVE FOR UPDATE TO authenticated, bot_installation, delegated
    USING (NOT archived) WITH CHECK (NOT archived);
CREATE POLICY fractioning_procedure_templates_blocked_select ON fractioning_procedure_templates AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY fractioning_procedure_templates_blocked_insert ON fractioning_procedure_templates AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY fractioning_procedure_templates_blocked_update ON fractioning_procedure_templates AS RESTRICTIVE FOR UPDATE TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())))
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

CREATE TABLE fractioning_procedures (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    FOREIGN KEY (namespace_id, id) REFERENCES procedures (namespace_id, id) ON DELETE CASCADE,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    fractioning_procedure_template_namespace_id UUID NOT NULL,
    fractioning_procedure_template_id UUID NOT NULL,
    fractioning_procedure_template_organization_namespace_id UUID NOT NULL,
    fractioning_procedure_template_organization_id UUID NOT NULL,
    FOREIGN KEY (fractioning_procedure_template_namespace_id, fractioning_procedure_template_id, fractioning_procedure_template_organization_namespace_id, fractioning_procedure_template_organization_id) REFERENCES fractioning_procedure_templates (namespace_id, id, organization_namespace_id, organization_id),
    status_id TEXT NOT NULL DEFAULT 'planned',
    mass_kg DOUBLE PRECISION CHECK (mass_kg > 0.0 AND mass_kg < 'Infinity'::double precision),
    FOREIGN KEY (namespace_id, id, fractioning_procedure_template_namespace_id, fractioning_procedure_template_id, status_id, organization_namespace_id, organization_id)
        REFERENCES procedures (namespace_id, id, procedure_template_namespace_id, procedure_template_id, status_id, organization_namespace_id, organization_id) ON DELETE CASCADE
        DEFERRABLE INITIALLY DEFERRED,
    CHECK (status_id <> 'completed' OR mass_kg IS NOT NULL),
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    fractioning_procedure_template_archived BOOLEAN NOT NULL DEFAULT FALSE,
    FOREIGN KEY (fractioning_procedure_template_namespace_id, fractioning_procedure_template_id, fractioning_procedure_template_archived, fractioning_procedure_template_organization_namespace_id, fractioning_procedure_template_organization_id) REFERENCES fractioning_procedure_templates (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (organization_namespace_id, organization_id, namespace_id, id, archived) REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE fractioning_procedures IS 'Recorded execution of a fractioning template.';
COMMENT ON COLUMN fractioning_procedures.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN fractioning_procedures.id IS 'Identity shared with the parent procedure.';
COMMENT ON COLUMN fractioning_procedures.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN fractioning_procedures.organization_id IS 'Organization containing the parent resource.';
COMMENT ON COLUMN fractioning_procedures.fractioning_procedure_template_namespace_id IS 'Namespace of `fractioning_procedure_template_id`.';
COMMENT ON COLUMN fractioning_procedures.fractioning_procedure_template_id IS 'Typed template executed by this procedure.';
COMMENT ON COLUMN fractioning_procedures.fractioning_procedure_template_organization_namespace_id IS 'Namespace of `fractioning_procedure_template_organization_id`.';
COMMENT ON COLUMN fractioning_procedures.fractioning_procedure_template_organization_id IS 'connetto organization owning the row named by `fractioning_procedure_template_id`.';
COMMENT ON COLUMN fractioning_procedures.status_id IS 'Execution status copied from the parent procedure.';
COMMENT ON COLUMN fractioning_procedures.mass_kg IS 'Mass in kilograms.';
COMMENT ON COLUMN fractioning_procedures.archived IS 'Archive state inherited from this resource.';
COMMENT ON COLUMN fractioning_procedures.fractioning_procedure_template_archived IS 'Archive state of the row named by `fractioning_procedure_template_id`.';
-- Supports lookups by `fractioning_procedure_template_id` and the foreign key check from `fractioning_procedure_templates`.
CREATE INDEX ON fractioning_procedures (fractioning_procedure_template_namespace_id, fractioning_procedure_template_id);
INSERT INTO table_names (id) VALUES ('fractioning_procedures');
UPDATE table_names SET instance_table_name_id = 'fractioning_procedures'
    WHERE id = 'fractioning_procedure_templates';
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'fractioning_procedures'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id = 'procedures'
    UNION SELECT 'fractioning_procedures', 'fractioning_procedures';
-- Rejects a `fractioning_procedures` row off the path of its procedure's `table_name_id` or inserted closed.
CREATE TRIGGER fractioning_procedures_guard AFTER INSERT ON fractioning_procedures
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_subtype();
-- Rejects a changed `fractioning_procedures` row of a closed procedure.
CREATE TRIGGER fractioning_procedures_guard_update AFTER UPDATE OF namespace_id, id, fractioning_procedure_template_namespace_id, fractioning_procedure_template_id, status_id, mass_kg ON fractioning_procedures
    FOR EACH ROW WHEN ((OLD.namespace_id, OLD.id) IS DISTINCT FROM (NEW.namespace_id, NEW.id)
        OR (OLD.fractioning_procedure_template_namespace_id, OLD.fractioning_procedure_template_id) IS DISTINCT FROM (NEW.fractioning_procedure_template_namespace_id, NEW.fractioning_procedure_template_id)
        OR OLD.status_id IS DISTINCT FROM NEW.status_id
        OR OLD.mass_kg IS DISTINCT FROM NEW.mass_kg) EXECUTE FUNCTION guard_procedure_subtype();
-- Rejects deleting the `fractioning_procedures` row of a closed procedure that still exists.
CREATE TRIGGER fractioning_procedures_delete_guard BEFORE DELETE ON fractioning_procedures
    FOR EACH ROW EXECUTE FUNCTION guard_procedure_subtype();

-- Writes a procedure's new status into its `fractioning_procedures` row, whose deferred
-- foreign key holds it equal to the procedure at commit.
CREATE FUNCTION copy_fractioning_procedures_status() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    UPDATE public.fractioning_procedures SET status_id = NEW.status_id WHERE (namespace_id, id) = (NEW.namespace_id, NEW.id);
    RETURN NULL;
END;
$$;
REVOKE ALL ON fractioning_procedures FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT UPDATE (status_id) ON fractioning_procedures TO aps_writer;
ALTER FUNCTION copy_fractioning_procedures_status() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION copy_fractioning_procedures_status() FROM PUBLIC;
-- Copies a changed procedure status into its `fractioning_procedures` row.
CREATE TRIGGER procedures_status_copy_fractioning_procedures AFTER UPDATE OF status_id ON procedures
    FOR EACH ROW WHEN (OLD.status_id IS DISTINCT FROM NEW.status_id) EXECUTE FUNCTION copy_fractioning_procedures_status();

-- Rejects at commit a procedure without the `fractioning_procedures` row its table requires.
CREATE FUNCTION require_fractioning_procedures_row() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    row_namespace_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.namespace_id ELSE NEW.namespace_id END;
    row_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.id ELSE NEW.id END;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.procedures root
        JOIN public.table_name_ancestors path ON path.descendant_table_name_id = root.table_name_id
        WHERE (root.namespace_id, root.id) = (row_namespace_id, row_id) AND path.ancestor_table_name_id = 'fractioning_procedures'::public.table_kind
    ) AND NOT EXISTS (SELECT 1 FROM public.fractioning_procedures row WHERE (row.namespace_id, row.id) = (row_namespace_id, row_id)) THEN
        RAISE EXCEPTION '% names a table extending % but has no row there', row_id, 'fractioning_procedures'
            USING ERRCODE = 'foreign_key_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_fractioning_procedures_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_fractioning_procedures_row() FROM PUBLIC;
-- Requires the `fractioning_procedures` row of a procedure inserted with that table name.
CREATE CONSTRAINT TRIGGER fractioning_procedures_row AFTER INSERT ON procedures
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'fractioning_procedures')
    EXECUTE FUNCTION require_fractioning_procedures_row();
-- Keeps a procedure from losing its `fractioning_procedures` row.
CREATE CONSTRAINT TRIGGER fractioning_procedures_kept AFTER DELETE ON fractioning_procedures
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_fractioning_procedures_row();

-- Copies its procedure's status into a new `fractioning_procedures` row.
CREATE FUNCTION initialize_fractioning_procedures_status() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    parent_status TEXT;
BEGIN
    SELECT procedure.status_id INTO parent_status
    FROM public.procedures procedure
    WHERE (procedure.namespace_id, procedure.id) = (NEW.namespace_id, NEW.id)
        AND (procedure.procedure_template_namespace_id, procedure.procedure_template_id) = (NEW.fractioning_procedure_template_namespace_id, NEW.fractioning_procedure_template_id)
        AND (procedure.organization_namespace_id, procedure.organization_id) = (NEW.organization_namespace_id, NEW.organization_id);
    IF FOUND THEN
        NEW.status_id := parent_status;
    END IF;
    RETURN NEW;
END;
$$;
ALTER FUNCTION initialize_fractioning_procedures_status() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION initialize_fractioning_procedures_status() FROM PUBLIC;
-- Gives a new `fractioning_procedures` row the status of its procedure.
CREATE TRIGGER fractioning_procedures_status_initialize BEFORE INSERT ON fractioning_procedures
    FOR EACH ROW EXECUTE FUNCTION initialize_fractioning_procedures_status();

GRANT SELECT, INSERT (namespace_id, id, organization_namespace_id, organization_id, fractioning_procedure_template_namespace_id, fractioning_procedure_template_id, fractioning_procedure_template_organization_namespace_id, fractioning_procedure_template_organization_id, mass_kg, archived, fractioning_procedure_template_archived), UPDATE (mass_kg) ON fractioning_procedures TO authenticated, bot_installation, delegated;
ALTER TABLE fractioning_procedures ENABLE ROW LEVEL SECURITY;
ALTER TABLE fractioning_procedures FORCE ROW LEVEL SECURITY;
CREATE POLICY fractioning_procedures_select ON fractioning_procedures FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY fractioning_procedures_insert ON fractioning_procedures FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace()) AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))) AND ((fractioning_procedure_template_organization_namespace_id, fractioning_procedure_template_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (fractioning_procedure_template_namespace_id, fractioning_procedure_template_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY fractioning_procedures_update ON fractioning_procedures FOR UPDATE TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))))
    WITH CHECK (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY fractioning_procedures_archived_insert ON fractioning_procedures AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived AND NOT fractioning_procedure_template_archived);
CREATE POLICY fractioning_procedures_archived_update ON fractioning_procedures AS RESTRICTIVE FOR UPDATE TO authenticated, bot_installation, delegated
    USING (NOT archived) WITH CHECK (NOT archived);
CREATE POLICY fractioning_procedures_blocked_select ON fractioning_procedures AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY fractioning_procedures_blocked_insert ON fractioning_procedures AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY fractioning_procedures_blocked_update ON fractioning_procedures AS RESTRICTIVE FOR UPDATE TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())))
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

-- Records every change in connetto's `audit_events`.
CREATE TRIGGER fractioning_procedure_templates_audit AFTER INSERT OR DELETE ON fractioning_procedure_templates
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `fractioning_procedure_templates` row in connetto's `audit_events`.
CREATE TRIGGER fractioning_procedure_templates_update_audit AFTER UPDATE ON fractioning_procedure_templates
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every new or deleted `fractioning_procedures` row in connetto's `audit_events`.
CREATE TRIGGER fractioning_procedures_audit AFTER INSERT OR DELETE ON fractioning_procedures
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `fractioning_procedures` row in connetto's `audit_events`.
CREATE TRIGGER fractioning_procedures_update_audit AFTER UPDATE ON fractioning_procedures
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();

-- Supports lookups by `source_sample_model_id` and the foreign key check from `sample_models`.
CREATE INDEX ON public.fractioning_procedure_templates (source_sample_model_namespace_id, source_sample_model_id);
-- Supports lookups by `source_sample_slot_id` and the foreign key check from `procedure_template_slots`.
CREATE INDEX ON public.fractioning_procedure_templates (source_sample_slot_namespace_id, source_sample_slot_id);

-- Checks the typed slot contract of the fragment and fraction slots after definition edits.
CREATE FUNCTION public.check_fractioning_slots() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    fragment_placed_into_slot_namespace UUID;
    fragment_placed_into_slot UUID;
    fraction_slot_namespace UUID;
    fraction_slot UUID;
BEGIN
    SELECT template.fragment_placed_into_slot_namespace_id, template.fragment_placed_into_slot_id, template.fraction_slot_namespace_id, template.fraction_slot_id
    INTO fragment_placed_into_slot_namespace, fragment_placed_into_slot, fraction_slot_namespace, fraction_slot
    FROM public.fractioning_procedure_templates template
    WHERE (template.namespace_id, template.id) = (NEW.namespace_id, NEW.id);
    PERFORM public.require_single_typed_slot(NEW.namespace_id, NEW.id, fragment_placed_into_slot_namespace, fragment_placed_into_slot);
    PERFORM public.require_single_typed_slot(NEW.namespace_id, NEW.id, fraction_slot_namespace, fraction_slot);
    RETURN NULL;
END;
$$;
ALTER FUNCTION public.check_fractioning_slots() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION public.check_fractioning_slots() FROM PUBLIC;

-- Checks the fractioning slot contract after cardinality edits.
CREATE FUNCTION public.check_fractioning_slot_cardinality() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    fragment_placed_into_slot_namespace UUID;
    fragment_placed_into_slot UUID;
    fraction_slot_namespace UUID;
    fraction_slot UUID;
BEGIN
    SELECT template.fragment_placed_into_slot_namespace_id, template.fragment_placed_into_slot_id, template.fraction_slot_namespace_id, template.fraction_slot_id
    INTO fragment_placed_into_slot_namespace, fragment_placed_into_slot, fraction_slot_namespace, fraction_slot
    FROM public.fractioning_procedure_templates template
    WHERE (template.namespace_id, template.id) = (NEW.procedure_template_namespace_id, NEW.procedure_template_id)
      AND ((template.fragment_placed_into_slot_namespace_id, template.fragment_placed_into_slot_id) = (NEW.namespace_id, NEW.id) OR (template.fraction_slot_namespace_id, template.fraction_slot_id) = (NEW.namespace_id, NEW.id));
    PERFORM public.require_single_typed_slot(NEW.procedure_template_namespace_id, NEW.procedure_template_id, fragment_placed_into_slot_namespace, fragment_placed_into_slot);
    PERFORM public.require_single_typed_slot(NEW.procedure_template_namespace_id, NEW.procedure_template_id, fraction_slot_namespace, fraction_slot);
    RETURN NULL;
END;
$$;
ALTER FUNCTION public.check_fractioning_slot_cardinality() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION public.check_fractioning_slot_cardinality() FROM PUBLIC;
GRANT SELECT ON public.fractioning_procedure_templates TO aps_writer;
-- Requires at commit the fragment destination and fraction slots of a written fractioning template to bind exactly one asset each.
CREATE CONSTRAINT TRIGGER fractioning_template_slots AFTER INSERT OR UPDATE OF namespace_id, id, source_sample_slot_namespace_id, source_sample_slot_id, source_sample_model_namespace_id, source_sample_model_id, source_sample_slot_role_id, weighed_with_slot_namespace_id, weighed_with_slot_id, weighed_with_model_namespace_id, weighed_with_model_id, weighed_with_slot_role_id, fragment_container_slot_namespace_id, fragment_container_slot_id, fragment_container_model_namespace_id, fragment_container_model_id, fragment_container_slot_role_id, fragment_placed_into_slot_namespace_id, fragment_placed_into_slot_id, fragment_placed_into_model_namespace_id, fragment_placed_into_model_id, fragment_placed_into_slot_role_id, fraction_slot_namespace_id, fraction_slot_id, fraction_model_namespace_id, fraction_model_id, fraction_slot_role_id, mass_kg, tolerance_percentage ON public.fractioning_procedure_templates
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION public.check_fractioning_slots();
-- Rechecks at commit the single-asset slots of a fractioning template after a count change.
CREATE CONSTRAINT TRIGGER fractioning_slot_cardinality AFTER UPDATE OF minimum_count, maximum_count ON public.procedure_template_slots
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW
    WHEN (OLD.minimum_count IS DISTINCT FROM NEW.minimum_count OR OLD.maximum_count IS DISTINCT FROM NEW.maximum_count)
    EXECUTE FUNCTION public.check_fractioning_slot_cardinality();
