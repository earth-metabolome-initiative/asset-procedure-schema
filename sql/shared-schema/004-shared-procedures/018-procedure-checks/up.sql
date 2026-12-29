-- Marks a volumetric model as relied on, after any concurrent change of its
-- volume commits, so the caller reads the volume that stays.
CREATE FUNCTION use_volumetric_model(used_model_namespace_id UUID, used_model_id UUID) RETURNS VOID
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    PERFORM authz.refuse_repeatable_read();
    UPDATE public.volumetric_container_models model SET in_use = TRUE WHERE (model.namespace_id, model.id) = (used_model_namespace_id, used_model_id) AND NOT model.in_use;
END;
$$;
ALTER FUNCTION use_volumetric_model(UUID, UUID) OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION use_volumetric_model(UUID, UUID) FROM PUBLIC;
GRANT SELECT, UPDATE (in_use) ON volumetric_container_models TO aps_writer;

-- Lists measured deviations visible to the caller.
CREATE FUNCTION procedure_deviations(checked_procedure_namespace_id UUID, checked_procedure_id UUID) RETURNS SETOF TEXT
LANGUAGE sql STABLE SET search_path = pg_catalog, pg_temp AS $$
SELECT parameter.name FROM public.procedure_parameter_values recorded JOIN public.procedure_template_parameters parameter ON (parameter.procedure_template_namespace_id, parameter.procedure_template_id, parameter.namespace_id, parameter.id) = (recorded.procedure_template_namespace_id, recorded.procedure_template_id, recorded.parameter_namespace_id, recorded.parameter_id) WHERE (recorded.procedure_namespace_id, recorded.procedure_id) = (checked_procedure_namespace_id, checked_procedure_id) AND (recorded.number_value < parameter.minimum_number OR recorded.number_value > parameter.maximum_number OR abs(recorded.number_value - recorded.instructed_number_value) > abs(recorded.instructed_number_value) * coalesce(parameter.tolerance_percentage, 0.0) / 100.0 OR recorded.text_value <> recorded.instructed_text_value OR recorded.boolean_value <> recorded.instructed_boolean_value)
UNION ALL
SELECT 'pressure_pa'::text FROM public.freeze_drying_procedures measured JOIN public.freeze_drying_procedure_templates template ON (template.namespace_id, template.id) = (measured.freeze_drying_procedure_template_namespace_id, measured.freeze_drying_procedure_template_id) WHERE (measured.namespace_id, measured.id) = (checked_procedure_namespace_id, checked_procedure_id) AND abs(measured.pressure_pa - template.pressure_pa) > template.pressure_pa * template.pressure_pa_tolerance_percentage / 100.0
UNION ALL
SELECT 'speed_rpm'::text FROM public.centrifuge_procedures measured JOIN public.centrifuge_procedure_templates template ON (template.namespace_id, template.id) = (measured.centrifuge_procedure_template_namespace_id, measured.centrifuge_procedure_template_id) WHERE (measured.namespace_id, measured.id) = (checked_procedure_namespace_id, checked_procedure_id) AND abs(measured.speed_rpm - template.speed_rpm) > template.speed_rpm * template.speed_rpm_tolerance_percentage / 100.0
UNION ALL
SELECT 'frequency_hz'::text FROM public.ball_mill_procedures measured JOIN public.ball_mill_procedure_templates template ON (template.namespace_id, template.id) = (measured.ball_mill_procedure_template_namespace_id, measured.ball_mill_procedure_template_id) WHERE (measured.namespace_id, measured.id) = (checked_procedure_namespace_id, checked_procedure_id) AND abs(measured.frequency_hz - template.frequency_hz) > template.frequency_hz * template.frequency_hz_tolerance_percentage / 100.0
UNION ALL
SELECT 'temperature_k'::text FROM public.storage_procedures measured JOIN public.storage_procedure_templates template ON (template.namespace_id, template.id) = (measured.storage_procedure_template_namespace_id, measured.storage_procedure_template_id) WHERE (measured.namespace_id, measured.id) = (checked_procedure_namespace_id, checked_procedure_id) AND abs(measured.temperature_k - template.temperature_k) > template.temperature_k * template.temperature_tolerance_percentage / 100.0
UNION ALL
SELECT 'temperature_k'::text FROM public.freezing_procedures measured JOIN public.freezing_procedure_templates template ON (template.namespace_id, template.id) = (measured.freezing_procedure_template_namespace_id, measured.freezing_procedure_template_id) WHERE (measured.namespace_id, measured.id) = (checked_procedure_namespace_id, checked_procedure_id) AND abs(measured.temperature_k - template.temperature_k) > template.temperature_k * template.temperature_tolerance_percentage / 100.0
UNION ALL
SELECT 'duration_s'::text FROM public.freezing_procedures measured JOIN public.freezing_procedure_templates template ON (template.namespace_id, template.id) = (measured.freezing_procedure_template_namespace_id, measured.freezing_procedure_template_id) JOIN public.procedures run ON (run.namespace_id, run.id) = (measured.namespace_id, measured.id) AND (run.organization_namespace_id, run.organization_id) = (measured.organization_namespace_id, measured.organization_id) WHERE (measured.namespace_id, measured.id) = (checked_procedure_namespace_id, checked_procedure_id) AND abs(EXTRACT(EPOCH FROM (run.ended_at - run.started_at)) - template.duration_s) > template.duration_s * template.duration_tolerance_percentage / 100.0
UNION ALL
SELECT 'temperature_k'::text FROM public.freeze_drying_procedures measured JOIN public.freeze_drying_procedure_templates template ON (template.namespace_id, template.id) = (measured.freeze_drying_procedure_template_namespace_id, measured.freeze_drying_procedure_template_id) WHERE (measured.namespace_id, measured.id) = (checked_procedure_namespace_id, checked_procedure_id) AND abs(measured.temperature_k - template.temperature_k) > template.temperature_k * template.temperature_tolerance_percentage / 100.0
UNION ALL
SELECT 'duration_s'::text FROM public.freeze_drying_procedures measured JOIN public.freeze_drying_procedure_templates template ON (template.namespace_id, template.id) = (measured.freeze_drying_procedure_template_namespace_id, measured.freeze_drying_procedure_template_id) JOIN public.procedures run ON (run.namespace_id, run.id) = (measured.namespace_id, measured.id) AND (run.organization_namespace_id, run.organization_id) = (measured.organization_namespace_id, measured.organization_id) WHERE (measured.namespace_id, measured.id) = (checked_procedure_namespace_id, checked_procedure_id) AND abs(EXTRACT(EPOCH FROM (run.ended_at - run.started_at)) - template.duration_s) > template.duration_s * template.duration_tolerance_percentage / 100.0
UNION ALL
SELECT 'temperature_k'::text FROM public.centrifuge_procedures measured JOIN public.centrifuge_procedure_templates template ON (template.namespace_id, template.id) = (measured.centrifuge_procedure_template_namespace_id, measured.centrifuge_procedure_template_id) WHERE (measured.namespace_id, measured.id) = (checked_procedure_namespace_id, checked_procedure_id) AND abs(measured.temperature_k - template.temperature_k) > template.temperature_k * template.temperature_tolerance_percentage / 100.0
UNION ALL
SELECT 'duration_s'::text FROM public.centrifuge_procedures measured JOIN public.centrifuge_procedure_templates template ON (template.namespace_id, template.id) = (measured.centrifuge_procedure_template_namespace_id, measured.centrifuge_procedure_template_id) JOIN public.procedures run ON (run.namespace_id, run.id) = (measured.namespace_id, measured.id) AND (run.organization_namespace_id, run.organization_id) = (measured.organization_namespace_id, measured.organization_id) WHERE (measured.namespace_id, measured.id) = (checked_procedure_namespace_id, checked_procedure_id) AND abs(EXTRACT(EPOCH FROM (run.ended_at - run.started_at)) - template.duration_s) > template.duration_s * template.duration_tolerance_percentage / 100.0
UNION ALL
SELECT 'temperature_k'::text FROM public.ball_mill_procedures measured JOIN public.ball_mill_procedure_templates template ON (template.namespace_id, template.id) = (measured.ball_mill_procedure_template_namespace_id, measured.ball_mill_procedure_template_id) WHERE (measured.namespace_id, measured.id) = (checked_procedure_namespace_id, checked_procedure_id) AND abs(measured.temperature_k - template.temperature_k) > template.temperature_k * template.temperature_tolerance_percentage / 100.0
UNION ALL
SELECT 'duration_s'::text FROM public.ball_mill_procedures measured JOIN public.ball_mill_procedure_templates template ON (template.namespace_id, template.id) = (measured.ball_mill_procedure_template_namespace_id, measured.ball_mill_procedure_template_id) JOIN public.procedures run ON (run.namespace_id, run.id) = (measured.namespace_id, measured.id) AND (run.organization_namespace_id, run.organization_id) = (measured.organization_namespace_id, measured.organization_id) WHERE (measured.namespace_id, measured.id) = (checked_procedure_namespace_id, checked_procedure_id) AND abs(EXTRACT(EPOCH FROM (run.ended_at - run.started_at)) - template.duration_s) > template.duration_s * template.duration_tolerance_percentage / 100.0
UNION ALL
SELECT 'mass_kg'::text FROM public.fractioning_procedures measured JOIN public.fractioning_procedure_templates template ON (template.namespace_id, template.id) = (measured.fractioning_procedure_template_namespace_id, measured.fractioning_procedure_template_id) WHERE (measured.namespace_id, measured.id) = (checked_procedure_namespace_id, checked_procedure_id) AND abs(measured.mass_kg - template.mass_kg) > template.mass_kg * template.tolerance_percentage / 100.0
UNION ALL
SELECT 'volume_l'::text FROM public.pouring_procedures measured JOIN public.pouring_procedure_templates template ON (template.namespace_id, template.id) = (measured.pouring_procedure_template_namespace_id, measured.pouring_procedure_template_id) WHERE (measured.namespace_id, measured.id) = (checked_procedure_namespace_id, checked_procedure_id) AND (abs(measured.volume_l - template.volume_l) > template.volume_l * template.volume_l_tolerance_percentage / 100.0 OR EXISTS (SELECT 1 FROM public.procedure_assets binding JOIN public.volumetric_container_models model ON (model.namespace_id, model.id) = (binding.asset_model_namespace_id, binding.asset_model_id) WHERE (binding.procedure_namespace_id, binding.procedure_id) = (measured.namespace_id, measured.id) AND (binding.slot_namespace_id, binding.slot_id) = (template.poured_into_slot_namespace_id, template.poured_into_slot_id) AND measured.volume_l > model.volume_l))
UNION ALL
SELECT 'volume_l'::text FROM public.aliquoting_procedures measured JOIN public.aliquoting_procedure_templates template ON (template.namespace_id, template.id) = (measured.aliquoting_procedure_template_namespace_id, measured.aliquoting_procedure_template_id) WHERE (measured.namespace_id, measured.id) = (checked_procedure_namespace_id, checked_procedure_id) AND (abs(measured.volume_l - template.volume_l) > template.volume_l * template.volume_l_tolerance_percentage / 100.0 OR EXISTS (SELECT 1 FROM public.procedure_assets binding JOIN public.volumetric_container_models model ON (model.namespace_id, model.id) = (binding.asset_model_namespace_id, binding.asset_model_id) WHERE (binding.procedure_namespace_id, binding.procedure_id) = (measured.namespace_id, measured.id) AND (binding.slot_namespace_id, binding.slot_id) = (template.aliquoted_into_slot_namespace_id, template.aliquoted_into_slot_id) AND measured.volume_l > model.volume_l))
UNION ALL
SELECT 'volume_l'::text FROM public.supernatant_procedures measured JOIN public.supernatant_procedure_templates template ON (template.namespace_id, template.id) = (measured.supernatant_procedure_template_namespace_id, measured.supernatant_procedure_template_id) WHERE (measured.namespace_id, measured.id) = (checked_procedure_namespace_id, checked_procedure_id) AND (abs(measured.volume_l - template.volume_l) > template.volume_l * template.volume_l_tolerance_percentage / 100.0 OR EXISTS (SELECT 1 FROM public.procedure_assets binding JOIN public.volumetric_container_models model ON (model.namespace_id, model.id) = (binding.asset_model_namespace_id, binding.asset_model_id) WHERE (binding.procedure_namespace_id, binding.procedure_id) = (measured.namespace_id, measured.id) AND (binding.slot_namespace_id, binding.slot_id) = (template.supernatant_destination_slot_namespace_id, template.supernatant_destination_slot_id) AND measured.volume_l > model.volume_l))
UNION ALL
SELECT 'bead_count'::text FROM public.ball_mill_procedures measured JOIN public.ball_mill_procedure_templates template ON (template.namespace_id, template.id) = (measured.ball_mill_procedure_template_namespace_id, measured.ball_mill_procedure_template_id) WHERE (measured.namespace_id, measured.id) = (checked_procedure_namespace_id, checked_procedure_id) AND template.bead_count::bigint <> (SELECT count(*) FROM public.procedure_assets binding WHERE (binding.procedure_namespace_id, binding.procedure_id) = (measured.namespace_id, measured.id) AND (binding.slot_namespace_id, binding.slot_id) = (template.bead_slot_namespace_id, template.bead_slot_id))
$$;
ALTER FUNCTION procedure_deviations(UUID, UUID) OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION procedure_deviations(UUID, UUID) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION procedure_deviations(UUID, UUID) TO authenticated, bot_installation, delegated;

-- Requires a reason for a completed run's measured deviations.
CREATE FUNCTION check_procedure_deviations() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
DECLARE
    bound_model_namespace_id UUID;
    bound_model_id UUID;
BEGIN
    IF EXISTS (SELECT 1 FROM public.procedures run WHERE (run.namespace_id, run.id) = (NEW.namespace_id, NEW.id) AND run.status_id = 'completed') THEN
        FOR bound_model_namespace_id, bound_model_id IN SELECT DISTINCT binding.asset_model_namespace_id, binding.asset_model_id FROM public.procedure_assets binding
            WHERE (binding.procedure_namespace_id, binding.procedure_id) = (NEW.namespace_id, NEW.id) ORDER BY binding.asset_model_namespace_id, binding.asset_model_id
        LOOP
            PERFORM public.use_volumetric_model(bound_model_namespace_id, bound_model_id);
        END LOOP;
    END IF;
    IF EXISTS (SELECT 1 FROM public.procedures run WHERE (run.namespace_id, run.id) = (NEW.namespace_id, NEW.id) AND run.status_id = 'completed'
        AND (run.note IS NULL OR btrim(run.note) = '') AND EXISTS (SELECT 1 FROM public.procedure_deviations(run.namespace_id, run.id))) THEN
        RAISE EXCEPTION 'procedure % requires a note for its deviations', NEW.id USING ERRCODE = 'check_violation';
    END IF;
    RETURN NULL;
END;
$$;
ALTER FUNCTION check_procedure_deviations() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION check_procedure_deviations() FROM PUBLIC;
-- Rejects at commit a new `storage_procedures` row whose completed run leaves measured deviations unexplained.
CREATE CONSTRAINT TRIGGER storage_deviations AFTER INSERT ON storage_procedures
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION check_procedure_deviations();
-- Rejects at commit a changed `storage_procedures` row whose completed run leaves measured deviations unexplained.
CREATE CONSTRAINT TRIGGER storage_deviations_update AFTER UPDATE OF namespace_id, id, storage_procedure_template_namespace_id, storage_procedure_template_id, status_id, temperature_k ON storage_procedures
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN ((OLD.namespace_id, OLD.id) IS DISTINCT FROM (NEW.namespace_id, NEW.id) OR (OLD.storage_procedure_template_namespace_id, OLD.storage_procedure_template_id) IS DISTINCT FROM (NEW.storage_procedure_template_namespace_id, NEW.storage_procedure_template_id) OR OLD.status_id IS DISTINCT FROM NEW.status_id OR OLD.temperature_k IS DISTINCT FROM NEW.temperature_k) EXECUTE FUNCTION check_procedure_deviations();
-- Rejects at commit a new `freezing_procedures` row whose completed run leaves measured deviations unexplained.
CREATE CONSTRAINT TRIGGER freezing_deviations AFTER INSERT ON freezing_procedures
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION check_procedure_deviations();
-- Rejects at commit a changed `freezing_procedures` row whose completed run leaves measured deviations unexplained.
CREATE CONSTRAINT TRIGGER freezing_deviations_update AFTER UPDATE OF namespace_id, id, freezing_procedure_template_namespace_id, freezing_procedure_template_id, status_id, temperature_k ON freezing_procedures
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN ((OLD.namespace_id, OLD.id) IS DISTINCT FROM (NEW.namespace_id, NEW.id) OR (OLD.freezing_procedure_template_namespace_id, OLD.freezing_procedure_template_id) IS DISTINCT FROM (NEW.freezing_procedure_template_namespace_id, NEW.freezing_procedure_template_id) OR OLD.status_id IS DISTINCT FROM NEW.status_id OR OLD.temperature_k IS DISTINCT FROM NEW.temperature_k) EXECUTE FUNCTION check_procedure_deviations();
-- Rejects at commit a new `freeze_drying_procedures` row whose completed run leaves measured deviations unexplained.
CREATE CONSTRAINT TRIGGER freeze_drying_deviations AFTER INSERT ON freeze_drying_procedures
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION check_procedure_deviations();
-- Rejects at commit a changed `freeze_drying_procedures` row whose completed run leaves measured deviations unexplained.
CREATE CONSTRAINT TRIGGER freeze_drying_deviations_update AFTER UPDATE OF namespace_id, id, freeze_drying_procedure_template_namespace_id, freeze_drying_procedure_template_id, status_id, temperature_k, pressure_pa ON freeze_drying_procedures
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN ((OLD.namespace_id, OLD.id) IS DISTINCT FROM (NEW.namespace_id, NEW.id) OR (OLD.freeze_drying_procedure_template_namespace_id, OLD.freeze_drying_procedure_template_id) IS DISTINCT FROM (NEW.freeze_drying_procedure_template_namespace_id, NEW.freeze_drying_procedure_template_id) OR OLD.status_id IS DISTINCT FROM NEW.status_id OR OLD.temperature_k IS DISTINCT FROM NEW.temperature_k OR OLD.pressure_pa IS DISTINCT FROM NEW.pressure_pa) EXECUTE FUNCTION check_procedure_deviations();
-- Rejects at commit a new `centrifuge_procedures` row whose completed run leaves measured deviations unexplained.
CREATE CONSTRAINT TRIGGER centrifuge_deviations AFTER INSERT ON centrifuge_procedures
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION check_procedure_deviations();
-- Rejects at commit a changed `centrifuge_procedures` row whose completed run leaves measured deviations unexplained.
CREATE CONSTRAINT TRIGGER centrifuge_deviations_update AFTER UPDATE OF namespace_id, id, centrifuge_procedure_template_namespace_id, centrifuge_procedure_template_id, status_id, temperature_k, speed_rpm ON centrifuge_procedures
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN ((OLD.namespace_id, OLD.id) IS DISTINCT FROM (NEW.namespace_id, NEW.id) OR (OLD.centrifuge_procedure_template_namespace_id, OLD.centrifuge_procedure_template_id) IS DISTINCT FROM (NEW.centrifuge_procedure_template_namespace_id, NEW.centrifuge_procedure_template_id) OR OLD.status_id IS DISTINCT FROM NEW.status_id OR OLD.temperature_k IS DISTINCT FROM NEW.temperature_k OR OLD.speed_rpm IS DISTINCT FROM NEW.speed_rpm) EXECUTE FUNCTION check_procedure_deviations();
-- Rejects at commit a new `ball_mill_procedures` row whose completed run leaves measured deviations unexplained.
CREATE CONSTRAINT TRIGGER ball_mill_deviations AFTER INSERT ON ball_mill_procedures
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION check_procedure_deviations();
-- Rejects at commit a changed `ball_mill_procedures` row whose completed run leaves measured deviations unexplained.
CREATE CONSTRAINT TRIGGER ball_mill_deviations_update AFTER UPDATE OF namespace_id, id, ball_mill_procedure_template_namespace_id, ball_mill_procedure_template_id, status_id, temperature_k, frequency_hz ON ball_mill_procedures
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN ((OLD.namespace_id, OLD.id) IS DISTINCT FROM (NEW.namespace_id, NEW.id) OR (OLD.ball_mill_procedure_template_namespace_id, OLD.ball_mill_procedure_template_id) IS DISTINCT FROM (NEW.ball_mill_procedure_template_namespace_id, NEW.ball_mill_procedure_template_id) OR OLD.status_id IS DISTINCT FROM NEW.status_id OR OLD.temperature_k IS DISTINCT FROM NEW.temperature_k OR OLD.frequency_hz IS DISTINCT FROM NEW.frequency_hz) EXECUTE FUNCTION check_procedure_deviations();
-- Rejects at commit a new `pouring_procedures` row whose completed run leaves measured deviations unexplained.
CREATE CONSTRAINT TRIGGER pouring_deviations AFTER INSERT ON pouring_procedures
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION check_procedure_deviations();
-- Rejects at commit a changed `pouring_procedures` row whose completed run leaves measured deviations unexplained.
CREATE CONSTRAINT TRIGGER pouring_deviations_update AFTER UPDATE OF namespace_id, id, pouring_procedure_template_namespace_id, pouring_procedure_template_id, status_id, volume_l ON pouring_procedures
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN ((OLD.namespace_id, OLD.id) IS DISTINCT FROM (NEW.namespace_id, NEW.id) OR (OLD.pouring_procedure_template_namespace_id, OLD.pouring_procedure_template_id) IS DISTINCT FROM (NEW.pouring_procedure_template_namespace_id, NEW.pouring_procedure_template_id) OR OLD.status_id IS DISTINCT FROM NEW.status_id OR OLD.volume_l IS DISTINCT FROM NEW.volume_l) EXECUTE FUNCTION check_procedure_deviations();
-- Rejects at commit a new `aliquoting_procedures` row whose completed run leaves measured deviations unexplained.
CREATE CONSTRAINT TRIGGER aliquoting_deviations AFTER INSERT ON aliquoting_procedures
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION check_procedure_deviations();
-- Rejects at commit a changed `aliquoting_procedures` row whose completed run leaves measured deviations unexplained.
CREATE CONSTRAINT TRIGGER aliquoting_deviations_update AFTER UPDATE OF namespace_id, id, aliquoting_procedure_template_namespace_id, aliquoting_procedure_template_id, status_id, volume_l ON aliquoting_procedures
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN ((OLD.namespace_id, OLD.id) IS DISTINCT FROM (NEW.namespace_id, NEW.id) OR (OLD.aliquoting_procedure_template_namespace_id, OLD.aliquoting_procedure_template_id) IS DISTINCT FROM (NEW.aliquoting_procedure_template_namespace_id, NEW.aliquoting_procedure_template_id) OR OLD.status_id IS DISTINCT FROM NEW.status_id OR OLD.volume_l IS DISTINCT FROM NEW.volume_l) EXECUTE FUNCTION check_procedure_deviations();
-- Rejects at commit a new `supernatant_procedures` row whose completed run leaves measured deviations unexplained.
CREATE CONSTRAINT TRIGGER supernatant_deviations AFTER INSERT ON supernatant_procedures
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION check_procedure_deviations();
-- Rejects at commit a changed `supernatant_procedures` row whose completed run leaves measured deviations unexplained.
CREATE CONSTRAINT TRIGGER supernatant_deviations_update AFTER UPDATE OF namespace_id, id, supernatant_procedure_template_namespace_id, supernatant_procedure_template_id, status_id, volume_l ON supernatant_procedures
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN ((OLD.namespace_id, OLD.id) IS DISTINCT FROM (NEW.namespace_id, NEW.id) OR (OLD.supernatant_procedure_template_namespace_id, OLD.supernatant_procedure_template_id) IS DISTINCT FROM (NEW.supernatant_procedure_template_namespace_id, NEW.supernatant_procedure_template_id) OR OLD.status_id IS DISTINCT FROM NEW.status_id OR OLD.volume_l IS DISTINCT FROM NEW.volume_l) EXECUTE FUNCTION check_procedure_deviations();
-- Rejects at commit a new `fractioning_procedures` row whose completed run leaves measured deviations unexplained.
CREATE CONSTRAINT TRIGGER fractioning_deviations AFTER INSERT ON fractioning_procedures
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION check_procedure_deviations();
-- Rejects at commit a changed `fractioning_procedures` row whose completed run leaves measured deviations unexplained.
CREATE CONSTRAINT TRIGGER fractioning_deviations_update AFTER UPDATE OF namespace_id, id, fractioning_procedure_template_namespace_id, fractioning_procedure_template_id, status_id, mass_kg ON fractioning_procedures
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN ((OLD.namespace_id, OLD.id) IS DISTINCT FROM (NEW.namespace_id, NEW.id) OR (OLD.fractioning_procedure_template_namespace_id, OLD.fractioning_procedure_template_id) IS DISTINCT FROM (NEW.fractioning_procedure_template_namespace_id, NEW.fractioning_procedure_template_id) OR OLD.status_id IS DISTINCT FROM NEW.status_id OR OLD.mass_kg IS DISTINCT FROM NEW.mass_kg) EXECUTE FUNCTION check_procedure_deviations();

-- Rejects a pouring volume exceeding the capacity of the poured-into container model.
CREATE FUNCTION check_pouring_volume() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    PERFORM public.use_volumetric_model(NEW.poured_into_model_namespace_id, NEW.poured_into_model_id);
    IF NEW.volume_l > (SELECT model.volume_l FROM public.volumetric_container_models model WHERE (model.namespace_id, model.id) = (NEW.poured_into_model_namespace_id, NEW.poured_into_model_id)) THEN
        RAISE EXCEPTION 'transfer volume exceeds destination capacity' USING ERRCODE = 'check_violation';
    END IF;
    RETURN NEW;
END;
$$;
ALTER FUNCTION check_pouring_volume() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION check_pouring_volume() FROM PUBLIC;
-- Rejects a new pouring template whose volume exceeds its destination model's capacity.
CREATE TRIGGER pouring_template_volume AFTER INSERT ON pouring_procedure_templates
    FOR EACH ROW EXECUTE FUNCTION check_pouring_volume();
-- Rejects a changed pouring template whose volume exceeds its destination model's capacity.
CREATE TRIGGER pouring_template_volume_update AFTER UPDATE OF poured_into_model_namespace_id, poured_into_model_id, volume_l ON pouring_procedure_templates
    FOR EACH ROW WHEN ((OLD.poured_into_model_namespace_id, OLD.poured_into_model_id) IS DISTINCT FROM (NEW.poured_into_model_namespace_id, NEW.poured_into_model_id) OR OLD.volume_l IS DISTINCT FROM NEW.volume_l) EXECUTE FUNCTION check_pouring_volume();

-- Rejects an aliquot volume exceeding the capacity of the aliquoted-into container model.
CREATE FUNCTION check_aliquoting_volume() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    PERFORM public.use_volumetric_model(NEW.aliquoted_into_model_namespace_id, NEW.aliquoted_into_model_id);
    IF NEW.volume_l > (SELECT model.volume_l FROM public.volumetric_container_models model WHERE (model.namespace_id, model.id) = (NEW.aliquoted_into_model_namespace_id, NEW.aliquoted_into_model_id)) THEN
        RAISE EXCEPTION 'transfer volume exceeds destination capacity' USING ERRCODE = 'check_violation';
    END IF;
    RETURN NEW;
END;
$$;
ALTER FUNCTION check_aliquoting_volume() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION check_aliquoting_volume() FROM PUBLIC;
-- Rejects a new aliquoting template whose volume exceeds its destination model's capacity.
CREATE TRIGGER aliquoting_template_volume AFTER INSERT ON aliquoting_procedure_templates
    FOR EACH ROW EXECUTE FUNCTION check_aliquoting_volume();
-- Rejects a changed aliquoting template whose volume exceeds its destination model's capacity.
CREATE TRIGGER aliquoting_template_volume_update AFTER UPDATE OF aliquoted_into_model_namespace_id, aliquoted_into_model_id, volume_l ON aliquoting_procedure_templates
    FOR EACH ROW WHEN ((OLD.aliquoted_into_model_namespace_id, OLD.aliquoted_into_model_id) IS DISTINCT FROM (NEW.aliquoted_into_model_namespace_id, NEW.aliquoted_into_model_id) OR OLD.volume_l IS DISTINCT FROM NEW.volume_l) EXECUTE FUNCTION check_aliquoting_volume();

-- Rejects a supernatant volume exceeding the capacity of the destination container model.
CREATE FUNCTION check_supernatant_volume() RETURNS TRIGGER
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
BEGIN
    PERFORM public.use_volumetric_model(NEW.supernatant_destination_model_namespace_id, NEW.supernatant_destination_model_id);
    IF NEW.volume_l > (SELECT model.volume_l FROM public.volumetric_container_models model WHERE (model.namespace_id, model.id) = (NEW.supernatant_destination_model_namespace_id, NEW.supernatant_destination_model_id)) THEN
        RAISE EXCEPTION 'transfer volume exceeds destination capacity' USING ERRCODE = 'check_violation';
    END IF;
    RETURN NEW;
END;
$$;
ALTER FUNCTION check_supernatant_volume() OWNER TO aps_writer;
REVOKE EXECUTE ON FUNCTION check_supernatant_volume() FROM PUBLIC;
-- Rejects a new supernatant template whose volume exceeds its destination model's capacity.
CREATE TRIGGER supernatant_template_volume AFTER INSERT ON supernatant_procedure_templates
    FOR EACH ROW EXECUTE FUNCTION check_supernatant_volume();
-- Rejects a changed supernatant template whose volume exceeds its destination model's capacity.
CREATE TRIGGER supernatant_template_volume_update AFTER UPDATE OF supernatant_destination_model_namespace_id, supernatant_destination_model_id, volume_l ON supernatant_procedure_templates
    FOR EACH ROW WHEN ((OLD.supernatant_destination_model_namespace_id, OLD.supernatant_destination_model_id) IS DISTINCT FROM (NEW.supernatant_destination_model_namespace_id, NEW.supernatant_destination_model_id) OR OLD.volume_l IS DISTINCT FROM NEW.volume_l) EXECUTE FUNCTION check_supernatant_volume();
GRANT SELECT ON weighing_procedure_templates, weighing_procedures, storage_procedure_templates, storage_procedures, container_sealing_procedure_templates, container_sealing_procedures, disposal_procedure_templates, disposal_procedures, packaging_procedure_templates, packaging_procedures, photograph_procedure_templates, photograph_procedures, geopositioning_procedure_templates, geopositioning_procedures, freeze_drying_procedure_templates, freeze_drying_procedures, freezing_procedure_templates, freezing_procedures, fractioning_procedure_templates, fractioning_procedures, centrifuge_procedure_templates, centrifuge_procedures, ball_mill_procedure_templates, ball_mill_procedures, pouring_procedure_templates, pouring_procedures, aliquoting_procedure_templates, aliquoting_procedures, supernatant_procedure_templates, supernatant_procedures, harvesting_procedure_templates, harvesting_procedures, volumetric_container_models TO aps_writer;

-- Rejects at commit a new procedure whose completion leaves measured deviations unexplained.
CREATE CONSTRAINT TRIGGER procedures_measured_deviations AFTER INSERT ON procedures
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION check_procedure_deviations();
-- Rejects at commit a changed procedure whose completion leaves measured deviations unexplained.
CREATE CONSTRAINT TRIGGER procedures_measured_deviations_update AFTER UPDATE OF namespace_id, id, table_name_id, procedure_template_namespace_id, procedure_template_id, status_id, parent_procedure_namespace_id, parent_procedure_id, parent_template_namespace_id, parent_template_id, step_namespace_id, step_id, root_procedure_namespace_id, root_procedure_id, iteration, planned_for, started_at, ended_at, performed_by_id, note ON procedures
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN ((OLD.namespace_id, OLD.id) IS DISTINCT FROM (NEW.namespace_id, NEW.id) OR OLD.table_name_id IS DISTINCT FROM NEW.table_name_id OR (OLD.procedure_template_namespace_id, OLD.procedure_template_id) IS DISTINCT FROM (NEW.procedure_template_namespace_id, NEW.procedure_template_id) OR OLD.status_id IS DISTINCT FROM NEW.status_id OR (OLD.parent_procedure_namespace_id, OLD.parent_procedure_id) IS DISTINCT FROM (NEW.parent_procedure_namespace_id, NEW.parent_procedure_id) OR (OLD.parent_template_namespace_id, OLD.parent_template_id) IS DISTINCT FROM (NEW.parent_template_namespace_id, NEW.parent_template_id) OR (OLD.step_namespace_id, OLD.step_id) IS DISTINCT FROM (NEW.step_namespace_id, NEW.step_id) OR (OLD.root_procedure_namespace_id, OLD.root_procedure_id) IS DISTINCT FROM (NEW.root_procedure_namespace_id, NEW.root_procedure_id) OR OLD.iteration IS DISTINCT FROM NEW.iteration OR OLD.planned_for IS DISTINCT FROM NEW.planned_for OR OLD.started_at IS DISTINCT FROM NEW.started_at OR OLD.ended_at IS DISTINCT FROM NEW.ended_at OR OLD.performed_by_id IS DISTINCT FROM NEW.performed_by_id OR OLD.note IS DISTINCT FROM NEW.note) EXECUTE FUNCTION check_procedure_deviations();
