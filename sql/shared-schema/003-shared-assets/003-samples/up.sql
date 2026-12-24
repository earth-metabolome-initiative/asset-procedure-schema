-- Migration: Shared Assets / Samples
-- Purpose: Samples for project inventories.
-- APS placement
--   `resources` of kind `'ownable'`
--       +-- asset_models
--           +-- physical_asset_models
--               +-- sample_source_models
--               +-- sample_models
--       +-- assets
--           +-- physical_assets
--               +-- sample_sources
--               +-- samples
-- Commercial tables decision: No vendor model or lot specialization is required.

CREATE TABLE sample_source_models (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    FOREIGN KEY (namespace_id, id) REFERENCES physical_asset_models (namespace_id, id) ON DELETE CASCADE,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    UNIQUE (namespace_id, id, organization_namespace_id, organization_id),
    UNIQUE (namespace_id, id, archived, organization_namespace_id, organization_id),
    FOREIGN KEY (organization_namespace_id, organization_id, namespace_id, id, archived) REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE sample_source_models IS 'Catalog of model definitions for assets that can be sampled from.';
COMMENT ON COLUMN sample_source_models.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN sample_source_models.id IS 'Stable model identifier inherited from `physical_asset_models`.';
COMMENT ON COLUMN sample_source_models.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN sample_source_models.organization_id IS 'Organization containing this resource.';
COMMENT ON COLUMN sample_source_models.archived IS 'Archive state inherited from this resource.';
INSERT INTO table_names (id) VALUES ('sample_source_models');
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'sample_source_models'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id IN ('physical_asset_models')
    UNION SELECT 'sample_source_models', 'sample_source_models';
-- Rejects a `sample_source_models` row that is not on the path of its model's `table_name_id`.
CREATE TRIGGER sample_source_models_path AFTER INSERT ON sample_source_models
    FOR EACH ROW EXECUTE FUNCTION check_asset_model_subtype();

-- Rejects at commit a model without the `sample_source_models` row its table requires.
CREATE FUNCTION require_sample_source_models_row() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    row_namespace_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.namespace_id ELSE NEW.namespace_id END;
    row_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.id ELSE NEW.id END;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.asset_models root
        JOIN public.table_name_ancestors path ON path.descendant_table_name_id = root.table_name_id
        WHERE root.namespace_id = row_namespace_id AND root.id = row_id AND path.ancestor_table_name_id = 'sample_source_models'::public.table_kind
    ) AND NOT EXISTS (SELECT 1 FROM public.sample_source_models subtype WHERE subtype.namespace_id = row_namespace_id AND subtype.id = row_id) THEN
        RAISE EXCEPTION '% names a table extending % but has no row there', row_id, 'sample_source_models'
            USING ERRCODE = 'foreign_key_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_sample_source_models_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_sample_source_models_row() FROM PUBLIC;
REVOKE ALL ON sample_source_models FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT ON sample_source_models TO aps_writer;
-- Requires the `sample_source_models` row of a model inserted with that table name.
CREATE CONSTRAINT TRIGGER sample_source_models_row AFTER INSERT ON asset_models
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'sample_source_models')
    EXECUTE FUNCTION require_sample_source_models_row();
-- Keeps a model from losing its `sample_source_models` row.
CREATE CONSTRAINT TRIGGER sample_source_models_kept AFTER DELETE ON sample_source_models
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_sample_source_models_row();

CREATE TABLE sample_sources (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    FOREIGN KEY (namespace_id, id) REFERENCES physical_assets (namespace_id, id) ON DELETE CASCADE,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    sample_source_model_namespace_id UUID NOT NULL,
    sample_source_model_id UUID NOT NULL,
    sample_source_model_organization_namespace_id UUID NOT NULL,
    sample_source_model_organization_id UUID NOT NULL,
    FOREIGN KEY (sample_source_model_namespace_id, sample_source_model_id, sample_source_model_organization_namespace_id, sample_source_model_organization_id) REFERENCES sample_source_models (namespace_id, id, organization_namespace_id, organization_id),
    FOREIGN KEY (namespace_id, id, sample_source_model_namespace_id, sample_source_model_id) REFERENCES assets (namespace_id, id, model_namespace_id, model_id) ON DELETE CASCADE,
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    sample_source_model_archived BOOLEAN NOT NULL DEFAULT FALSE,
    FOREIGN KEY (sample_source_model_namespace_id, sample_source_model_id, sample_source_model_archived, sample_source_model_organization_namespace_id, sample_source_model_organization_id) REFERENCES sample_source_models (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (organization_namespace_id, organization_id, namespace_id, id, archived) REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE sample_sources IS 'Physical assets that can act as concrete sample sources.';
COMMENT ON COLUMN sample_sources.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN sample_sources.id IS 'Stable asset identifier inherited from `physical_assets`.';
COMMENT ON COLUMN sample_sources.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN sample_sources.organization_id IS 'Organization containing this resource.';
COMMENT ON COLUMN sample_sources.sample_source_model_namespace_id IS 'Namespace of `sample_source_model_id`.';
COMMENT ON COLUMN sample_sources.sample_source_model_id IS 'Source model instantiated by this physical source asset.';
COMMENT ON COLUMN sample_sources.sample_source_model_organization_namespace_id IS 'Namespace of `sample_source_model_organization_id`.';
COMMENT ON COLUMN sample_sources.sample_source_model_organization_id IS 'connetto organization owning the row named by `sample_source_model_id`.';
COMMENT ON COLUMN sample_sources.archived IS 'Archive state inherited from this resource.';
COMMENT ON COLUMN sample_sources.sample_source_model_archived IS 'Archive state of the row named by `sample_source_model_id`.';
-- Supports lookups by `sample_source_model_id` and the foreign key check from `sample_source_models`.
CREATE INDEX ON sample_sources (sample_source_model_namespace_id, sample_source_model_id);
INSERT INTO table_names (id) VALUES ('sample_sources');
UPDATE table_names SET instance_table_name_id = 'sample_sources'
    WHERE id = 'sample_source_models';
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'sample_sources'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id IN ('physical_assets')
    UNION SELECT 'sample_sources', 'sample_sources';
-- Rejects a `sample_sources` row that is not on the path of its asset's `table_name_id`.
CREATE TRIGGER sample_sources_path AFTER INSERT ON sample_sources
    FOR EACH ROW EXECUTE FUNCTION check_asset_subtype();

-- Rejects at commit a asset without the `sample_sources` row its table requires.
CREATE FUNCTION require_sample_sources_row() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    row_namespace_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.namespace_id ELSE NEW.namespace_id END;
    row_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.id ELSE NEW.id END;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.assets root
        JOIN public.table_name_ancestors path ON path.descendant_table_name_id = root.table_name_id
        WHERE root.namespace_id = row_namespace_id AND root.id = row_id AND path.ancestor_table_name_id = 'sample_sources'::public.table_kind
    ) AND NOT EXISTS (SELECT 1 FROM public.sample_sources subtype WHERE subtype.namespace_id = row_namespace_id AND subtype.id = row_id) THEN
        RAISE EXCEPTION '% names a table extending % but has no row there', row_id, 'sample_sources'
            USING ERRCODE = 'foreign_key_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_sample_sources_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_sample_sources_row() FROM PUBLIC;
REVOKE ALL ON sample_sources FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT ON sample_sources TO aps_writer;
-- Requires the `sample_sources` row of a asset inserted with that table name.
CREATE CONSTRAINT TRIGGER sample_sources_row AFTER INSERT ON assets
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'sample_sources')
    EXECUTE FUNCTION require_sample_sources_row();
-- Keeps a asset from losing its `sample_sources` row.
CREATE CONSTRAINT TRIGGER sample_sources_kept AFTER DELETE ON sample_sources
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_sample_sources_row();

CREATE TABLE sample_models (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    FOREIGN KEY (namespace_id, id) REFERENCES physical_asset_models (namespace_id, id) ON DELETE CASCADE,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    sample_source_model_namespace_id UUID NOT NULL,
    sample_source_model_id UUID NOT NULL,
    sample_source_model_organization_namespace_id UUID NOT NULL,
    sample_source_model_organization_id UUID NOT NULL,
    FOREIGN KEY (sample_source_model_namespace_id, sample_source_model_id, sample_source_model_organization_namespace_id, sample_source_model_organization_id) REFERENCES sample_source_models (namespace_id, id, organization_namespace_id, organization_id),
    UNIQUE (namespace_id, id, organization_namespace_id, organization_id),
    UNIQUE (namespace_id, id, sample_source_model_namespace_id, sample_source_model_id, organization_namespace_id, organization_id),
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    sample_source_model_archived BOOLEAN NOT NULL DEFAULT FALSE,
    UNIQUE (namespace_id, id, archived, organization_namespace_id, organization_id),
    FOREIGN KEY (sample_source_model_namespace_id, sample_source_model_id, sample_source_model_archived, sample_source_model_organization_namespace_id, sample_source_model_organization_id) REFERENCES sample_source_models (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (organization_namespace_id, organization_id, namespace_id, id, archived) REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE sample_models IS 'Catalog of sample models and the source-model family they require.';
COMMENT ON COLUMN sample_models.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN sample_models.id IS 'Stable model identifier inherited from `physical_asset_models`.';
COMMENT ON COLUMN sample_models.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN sample_models.organization_id IS 'Organization containing this resource.';
COMMENT ON COLUMN sample_models.sample_source_model_namespace_id IS 'Namespace of `sample_source_model_id`.';
COMMENT ON COLUMN sample_models.sample_source_model_id IS 'Source-model family that sample instances of this model must reference.';
COMMENT ON COLUMN sample_models.sample_source_model_organization_namespace_id IS 'Namespace of `sample_source_model_organization_id`.';
COMMENT ON COLUMN sample_models.sample_source_model_organization_id IS 'connetto organization owning the row named by `sample_source_model_id`.';
COMMENT ON COLUMN sample_models.archived IS 'Archive state inherited from this resource.';
COMMENT ON COLUMN sample_models.sample_source_model_archived IS 'Archive state of the row named by `sample_source_model_id`.';
-- Supports lookups by `sample_source_model_id` and the foreign key check from `sample_source_models`.
CREATE INDEX ON sample_models (sample_source_model_namespace_id, sample_source_model_id);
INSERT INTO table_names (id) VALUES ('sample_models');
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'sample_models'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id IN ('physical_asset_models')
    UNION SELECT 'sample_models', 'sample_models';
-- Rejects a `sample_models` row that is not on the path of its model's `table_name_id`.
CREATE TRIGGER sample_models_path AFTER INSERT ON sample_models
    FOR EACH ROW EXECUTE FUNCTION check_asset_model_subtype();

-- Rejects at commit a model without the `sample_models` row its table requires.
CREATE FUNCTION require_sample_models_row() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    row_namespace_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.namespace_id ELSE NEW.namespace_id END;
    row_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.id ELSE NEW.id END;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.asset_models root
        JOIN public.table_name_ancestors path ON path.descendant_table_name_id = root.table_name_id
        WHERE root.namespace_id = row_namespace_id AND root.id = row_id AND path.ancestor_table_name_id = 'sample_models'::public.table_kind
    ) AND NOT EXISTS (SELECT 1 FROM public.sample_models subtype WHERE subtype.namespace_id = row_namespace_id AND subtype.id = row_id) THEN
        RAISE EXCEPTION '% names a table extending % but has no row there', row_id, 'sample_models'
            USING ERRCODE = 'foreign_key_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_sample_models_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_sample_models_row() FROM PUBLIC;
REVOKE ALL ON sample_models FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT ON sample_models TO aps_writer;
-- Requires the `sample_models` row of a model inserted with that table name.
CREATE CONSTRAINT TRIGGER sample_models_row AFTER INSERT ON asset_models
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'sample_models')
    EXECUTE FUNCTION require_sample_models_row();
-- Keeps a model from losing its `sample_models` row.
CREATE CONSTRAINT TRIGGER sample_models_kept AFTER DELETE ON sample_models
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_sample_models_row();

-- Requires a sample model's source family to descend from its parent's. Sample
-- models are never updated, so the check of each child covers its pair.
CREATE FUNCTION check_sample_model_family() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.sample_models child
        JOIN public.asset_models model ON model.namespace_id = child.namespace_id AND model.id = child.id
        JOIN public.sample_models parent ON parent.namespace_id = model.parent_model_namespace_id AND parent.id = model.parent_model_id
        WHERE child.namespace_id = NEW.namespace_id AND child.id = NEW.id
          AND NOT EXISTS (
              SELECT 1 FROM public.asset_model_ancestors family
              WHERE family.descendant_model_namespace_id = child.sample_source_model_namespace_id AND family.descendant_model_id = child.sample_source_model_id
                AND family.ancestor_model_namespace_id = parent.sample_source_model_namespace_id AND family.ancestor_model_id = parent.sample_source_model_id
          )
    ) THEN
        RAISE EXCEPTION 'sample model source family must descend from its parent family'
            USING ERRCODE = 'check_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION check_sample_model_family() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION check_sample_model_family() FROM PUBLIC;
GRANT SELECT ON sample_models TO aps_writer;
-- Requires at commit the source family of a written sample model to descend from its parent's.
CREATE CONSTRAINT TRIGGER sample_models_family AFTER INSERT OR UPDATE OF namespace_id, id, sample_source_model_namespace_id, sample_source_model_id ON sample_models
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION check_sample_model_family();

CREATE TABLE samples (
    namespace_id UUID NOT NULL,
    id UUID NOT NULL,
    PRIMARY KEY (namespace_id, id),
    FOREIGN KEY (namespace_id, id) REFERENCES physical_assets (namespace_id, id) ON DELETE CASCADE,
    organization_namespace_id UUID NOT NULL,
    organization_id UUID NOT NULL,
    sample_model_namespace_id UUID NOT NULL,
    sample_model_id UUID NOT NULL,
    sample_model_organization_namespace_id UUID NOT NULL,
    sample_model_organization_id UUID NOT NULL,
    sample_source_model_namespace_id UUID NOT NULL,
    sample_source_model_id UUID NOT NULL,
    sample_source_model_organization_namespace_id UUID NOT NULL,
    sample_source_model_organization_id UUID NOT NULL,
    FOREIGN KEY (sample_source_model_namespace_id, sample_source_model_id, sample_source_model_organization_namespace_id, sample_source_model_organization_id) REFERENCES sample_source_models (namespace_id, id, organization_namespace_id, organization_id),
    FOREIGN KEY (namespace_id, id, sample_model_namespace_id, sample_model_id) REFERENCES assets (namespace_id, id, model_namespace_id, model_id) ON DELETE CASCADE,
    FOREIGN KEY (sample_model_namespace_id, sample_model_id, sample_source_model_namespace_id, sample_source_model_id, sample_model_organization_namespace_id, sample_model_organization_id) REFERENCES sample_models (namespace_id, id, sample_source_model_namespace_id, sample_source_model_id, organization_namespace_id, organization_id),
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    sample_model_archived BOOLEAN NOT NULL DEFAULT FALSE,
    sample_source_model_archived BOOLEAN NOT NULL DEFAULT FALSE,
    FOREIGN KEY (sample_model_namespace_id, sample_model_id, sample_model_archived, sample_model_organization_namespace_id, sample_model_organization_id) REFERENCES sample_models (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (sample_source_model_namespace_id, sample_source_model_id, sample_source_model_archived, sample_source_model_organization_namespace_id, sample_source_model_organization_id) REFERENCES sample_source_models (namespace_id, id, archived, organization_namespace_id, organization_id) ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED,
    FOREIGN KEY (organization_namespace_id, organization_id, namespace_id, id, archived) REFERENCES resources (organization_namespace_id, organization_id, namespace_id, id, archived) ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED
);
COMMENT ON TABLE samples IS 'Physical samples with their model''s required source family.';
COMMENT ON COLUMN samples.namespace_id IS 'Namespace this row''s identifier lives in.';
COMMENT ON COLUMN samples.id IS 'Stable asset identifier inherited from `physical_assets`.';
COMMENT ON COLUMN samples.organization_namespace_id IS 'Namespace of `organization_id`.';
COMMENT ON COLUMN samples.organization_id IS 'Organization containing this resource.';
COMMENT ON COLUMN samples.sample_model_namespace_id IS 'Namespace of `sample_model_id`.';
COMMENT ON COLUMN samples.sample_model_id IS 'Sample model instantiated by this physical sample.';
COMMENT ON COLUMN samples.sample_model_organization_namespace_id IS 'Namespace of `sample_model_organization_id`.';
COMMENT ON COLUMN samples.sample_model_organization_id IS 'connetto organization owning the row named by `sample_model_id`.';
COMMENT ON COLUMN samples.sample_source_model_namespace_id IS 'Namespace of `sample_source_model_id`.';
COMMENT ON COLUMN samples.sample_source_model_id IS 'Required source-model family of the sample model.';
COMMENT ON COLUMN samples.sample_source_model_organization_namespace_id IS 'Namespace of `sample_source_model_organization_id`.';
COMMENT ON COLUMN samples.sample_source_model_organization_id IS 'connetto organization owning the row named by `sample_source_model_id`.';
COMMENT ON COLUMN samples.archived IS 'Archive state inherited from this resource.';
COMMENT ON COLUMN samples.sample_model_archived IS 'Archive state of the row named by `sample_model_id`.';
COMMENT ON COLUMN samples.sample_source_model_archived IS 'Archive state of the row named by `sample_source_model_id`.';
-- Supports lookups by `sample_model_id` and `sample_source_model_id`, and the foreign key check from `sample_models`.
CREATE INDEX ON samples (sample_model_namespace_id, sample_model_id, sample_source_model_namespace_id, sample_source_model_id);
-- Supports lookups by `sample_source_model_id` and the foreign key check from `sample_source_models`.
CREATE INDEX ON samples (sample_source_model_namespace_id, sample_source_model_id);
INSERT INTO table_names (id) VALUES ('samples');
UPDATE table_names SET instance_table_name_id = 'samples'
    WHERE id = 'sample_models';
INSERT INTO table_name_ancestors (descendant_table_name_id, ancestor_table_name_id)
    SELECT 'samples'::table_kind, ancestor_table_name_id FROM table_name_ancestors WHERE descendant_table_name_id IN ('physical_assets')
    UNION SELECT 'samples', 'samples';
-- Rejects a `samples` row that is not on the path of its asset's `table_name_id`.
CREATE TRIGGER samples_path AFTER INSERT ON samples
    FOR EACH ROW EXECUTE FUNCTION check_asset_subtype();

-- Rejects at commit a asset without the `samples` row its table requires.
CREATE FUNCTION require_samples_row() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    row_namespace_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.namespace_id ELSE NEW.namespace_id END;
    row_id UUID := CASE TG_OP WHEN 'DELETE' THEN OLD.id ELSE NEW.id END;
BEGIN
    IF EXISTS (
        SELECT 1 FROM public.assets root
        JOIN public.table_name_ancestors path ON path.descendant_table_name_id = root.table_name_id
        WHERE root.namespace_id = row_namespace_id AND root.id = row_id AND path.ancestor_table_name_id = 'samples'::public.table_kind
    ) AND NOT EXISTS (SELECT 1 FROM public.samples subtype WHERE subtype.namespace_id = row_namespace_id AND subtype.id = row_id) THEN
        RAISE EXCEPTION '% names a table extending % but has no row there', row_id, 'samples'
            USING ERRCODE = 'foreign_key_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION require_samples_row() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION require_samples_row() FROM PUBLIC;
REVOKE ALL ON samples FROM PUBLIC, anon, bot, app_registrar, authenticated, bot_installation, delegated, identity_writer, account_service, enrolment_service, account_auditor, abuse_service, connetto_layer_owner, connetto_sync_service, connetto_log_service, connetto_file_service;
GRANT SELECT ON samples TO aps_writer;
-- Requires the `samples` row of a asset inserted with that table name.
CREATE CONSTRAINT TRIGGER samples_row AFTER INSERT ON assets
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (NEW.table_name_id = 'samples')
    EXECUTE FUNCTION require_samples_row();
-- Keeps a asset from losing its `samples` row.
CREATE CONSTRAINT TRIGGER samples_kept AFTER DELETE ON samples
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION require_samples_row();

GRANT SELECT, INSERT ON sample_source_models TO authenticated, bot_installation, delegated;
ALTER TABLE sample_source_models ENABLE ROW LEVEL SECURITY;
ALTER TABLE sample_source_models FORCE ROW LEVEL SECURITY;
CREATE POLICY sample_source_models_select ON sample_source_models FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY sample_source_models_insert ON sample_source_models FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE))));
CREATE POLICY sample_source_models_archived_insert ON sample_source_models AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived);
CREATE POLICY sample_source_models_blocked_select ON sample_source_models AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY sample_source_models_blocked_insert ON sample_source_models AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

GRANT SELECT, INSERT ON sample_sources TO authenticated, bot_installation, delegated;
ALTER TABLE sample_sources ENABLE ROW LEVEL SECURITY;
ALTER TABLE sample_sources FORCE ROW LEVEL SECURITY;
CREATE POLICY sample_sources_select ON sample_sources FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY sample_sources_insert ON sample_sources FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND ((sample_source_model_organization_namespace_id, sample_source_model_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (sample_source_model_namespace_id, sample_source_model_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY sample_sources_archived_insert ON sample_sources AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived AND NOT sample_source_model_archived);
CREATE POLICY sample_sources_blocked_select ON sample_sources AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY sample_sources_blocked_insert ON sample_sources AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

GRANT SELECT, INSERT ON sample_models TO authenticated, bot_installation, delegated;
ALTER TABLE sample_models ENABLE ROW LEVEL SECURITY;
ALTER TABLE sample_models FORCE ROW LEVEL SECURITY;
CREATE POLICY sample_models_select ON sample_models FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY sample_models_insert ON sample_models FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND ((sample_source_model_organization_namespace_id, sample_source_model_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (sample_source_model_namespace_id, sample_source_model_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY sample_models_archived_insert ON sample_models AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived AND NOT sample_source_model_archived);
CREATE POLICY sample_models_blocked_select ON sample_models AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY sample_models_blocked_insert ON sample_models AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

GRANT SELECT, INSERT ON samples TO authenticated, bot_installation, delegated;
ALTER TABLE samples ENABLE ROW LEVEL SECURITY;
ALTER TABLE samples FORCE ROW LEVEL SECURITY;
CREATE POLICY samples_select ON samples FOR SELECT TO authenticated, bot_installation, delegated
    USING (((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
        OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY samples_insert ON samples FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (namespace_id = (SELECT authz.caller_namespace())
        AND ((organization_namespace_id, organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('writer'::authz.role))
            OR (namespace_id, id) IN (SELECT * FROM authz.residual_read_resources('writer'::authz.role, TRUE)))
        AND ((sample_model_organization_namespace_id, sample_model_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (sample_model_namespace_id, sample_model_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE)))
        AND ((sample_source_model_organization_namespace_id, sample_source_model_organization_id, 'ownable'::authz.resource_kind) IN (SELECT * FROM authz.organization_kinds_with('reader'::authz.role))
            OR (sample_source_model_namespace_id, sample_source_model_id) IN (SELECT * FROM authz.residual_read_resources('reader'::authz.role, TRUE))));
CREATE POLICY samples_archived_insert ON samples AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT archived AND NOT sample_model_archived AND NOT sample_source_model_archived);
CREATE POLICY samples_blocked_select ON samples AS RESTRICTIVE FOR SELECT TO authenticated, bot_installation, delegated
    USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));
CREATE POLICY samples_blocked_insert ON samples AS RESTRICTIVE FOR INSERT TO authenticated, bot_installation, delegated
    WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));

-- Records every change in connetto's `audit_events`.
CREATE TRIGGER sample_source_models_audit AFTER INSERT OR DELETE ON sample_source_models
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `sample_source_models` row in connetto's `audit_events`.
CREATE TRIGGER sample_source_models_update_audit AFTER UPDATE ON sample_source_models
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every new or deleted `sample_sources` row in connetto's `audit_events`.
CREATE TRIGGER sample_sources_audit AFTER INSERT OR DELETE ON sample_sources
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `sample_sources` row in connetto's `audit_events`.
CREATE TRIGGER sample_sources_update_audit AFTER UPDATE ON sample_sources
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every new or deleted `sample_models` row in connetto's `audit_events`.
CREATE TRIGGER sample_models_audit AFTER INSERT OR DELETE ON sample_models
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `sample_models` row in connetto's `audit_events`.
CREATE TRIGGER sample_models_update_audit AFTER UPDATE ON sample_models
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every new or deleted `samples` row in connetto's `audit_events`.
CREATE TRIGGER samples_audit AFTER INSERT OR DELETE ON samples
    FOR EACH ROW EXECUTE FUNCTION authz_write.record_audit_event();
-- Records every changed `samples` row in connetto's `audit_events`.
CREATE TRIGGER samples_update_audit AFTER UPDATE ON samples
    FOR EACH ROW WHEN (OLD IS DISTINCT FROM NEW) EXECUTE FUNCTION authz_write.record_audit_event();
