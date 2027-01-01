CREATE POLICY aliquoting_procedure_templates_scope_read ON aliquoting_procedure_templates AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('aliquoting_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY aliquoting_procedure_templates_scope_insert ON aliquoting_procedure_templates AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('aliquoting_procedure_templates', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('aliquoting_procedure_templates', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_slots', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_templates', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('sample_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('volume_measuring_device_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('volumetric_container_models', 'read'::authz.list_verb)));

CREATE POLICY aliquoting_procedure_templates_scope_update ON aliquoting_procedure_templates AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('aliquoting_procedure_templates', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('aliquoting_procedure_templates', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('aliquoting_procedure_templates', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('aliquoting_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY aliquoting_procedures_scope_read ON aliquoting_procedures AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('aliquoting_procedures', 'read'::authz.list_verb)));

CREATE POLICY aliquoting_procedures_scope_insert ON aliquoting_procedures AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('aliquoting_procedures', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('aliquoting_procedures', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('aliquoting_procedure_templates', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedures', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb)));

CREATE POLICY aliquoting_procedures_scope_update ON aliquoting_procedures AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('aliquoting_procedures', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('aliquoting_procedures', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('aliquoting_procedures', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('aliquoting_procedures', 'read'::authz.list_verb)));

CREATE POLICY asset_collection_elements_scope_read ON asset_collection_elements AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('asset_collection_elements', 'read'::authz.list_verb)));

CREATE POLICY asset_collection_elements_scope_insert ON asset_collection_elements AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('asset_collection_elements', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('asset_collection_elements', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('assets', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('values', 'read'::authz.list_verb)));

CREATE POLICY asset_collection_elements_scope_update ON asset_collection_elements AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('asset_collection_elements', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('asset_collection_elements', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('asset_collection_elements', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('asset_collection_elements', 'read'::authz.list_verb)));

CREATE POLICY asset_lifecycle_facts_scope_read ON asset_lifecycle_facts AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('asset_lifecycle_facts', 'read'::authz.list_verb)));

CREATE POLICY asset_lifecycle_facts_scope_insert ON asset_lifecycle_facts AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('asset_lifecycle_facts', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('asset_lifecycle_facts', 'read'::authz.list_verb)));

CREATE POLICY asset_lifecycle_facts_scope_update ON asset_lifecycle_facts AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('asset_lifecycle_facts', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('asset_lifecycle_facts', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('asset_lifecycle_facts', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('asset_lifecycle_facts', 'read'::authz.list_verb)));

CREATE POLICY asset_model_ancestors_scope_read ON asset_model_ancestors AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('asset_model_ancestors', 'read'::authz.list_verb)));

CREATE POLICY asset_model_ancestors_scope_insert ON asset_model_ancestors AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('asset_model_ancestors', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('asset_model_ancestors', 'read'::authz.list_verb)));

CREATE POLICY asset_model_ancestors_scope_update ON asset_model_ancestors AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('asset_model_ancestors', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('asset_model_ancestors', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('asset_model_ancestors', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('asset_model_ancestors', 'read'::authz.list_verb)));

CREATE POLICY asset_model_drawings_scope_read ON asset_model_drawings AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('asset_model_drawings', 'read'::authz.list_verb)));

CREATE POLICY asset_model_drawings_scope_insert ON asset_model_drawings AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('asset_model_drawings', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('asset_model_drawings', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('asset_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('drawing_views', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('drawings', 'read'::authz.list_verb)));

CREATE POLICY asset_model_drawings_scope_update ON asset_model_drawings AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('asset_model_drawings', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('asset_model_drawings', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('asset_model_drawings', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('asset_model_drawings', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('drawings', 'read'::authz.list_verb)));

CREATE POLICY asset_model_drawings_scope_delete ON asset_model_drawings AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('asset_model_drawings', 'delete'::authz.list_verb))
    AND (SELECT authz.scope_allows('asset_model_drawings', 'read'::authz.list_verb)));

CREATE POLICY asset_models_scope_read ON asset_models AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('asset_models', 'read'::authz.list_verb)));

CREATE POLICY asset_models_scope_insert ON asset_models AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('asset_models', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('asset_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('table_names', 'read'::authz.list_verb)));

CREATE POLICY asset_models_scope_update ON asset_models AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('asset_models', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('asset_models', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('asset_models', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('asset_models', 'read'::authz.list_verb)));

CREATE POLICY asset_move_kinds_scope_read ON asset_move_kinds AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('asset_move_kinds', 'read'::authz.list_verb)));

CREATE POLICY asset_move_kinds_scope_insert ON asset_move_kinds AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('asset_move_kinds', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('asset_move_kinds', 'read'::authz.list_verb)));

CREATE POLICY asset_move_kinds_scope_update ON asset_move_kinds AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('asset_move_kinds', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('asset_move_kinds', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('asset_move_kinds', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('asset_move_kinds', 'read'::authz.list_verb)));

CREATE POLICY asset_moves_scope_read ON asset_moves AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('asset_moves', 'read'::authz.list_verb)));

CREATE POLICY asset_moves_scope_insert ON asset_moves AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('asset_moves', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('asset_moves', 'read'::authz.list_verb)));

CREATE POLICY asset_moves_scope_update ON asset_moves AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('asset_moves', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('asset_moves', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('asset_moves', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('asset_moves', 'read'::authz.list_verb)));

CREATE POLICY asset_outcome_kinds_scope_read ON asset_outcome_kinds AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('asset_outcome_kinds', 'read'::authz.list_verb)));

CREATE POLICY asset_outcome_kinds_scope_insert ON asset_outcome_kinds AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('asset_outcome_kinds', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('asset_outcome_kinds', 'read'::authz.list_verb)));

CREATE POLICY asset_outcome_kinds_scope_update ON asset_outcome_kinds AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('asset_outcome_kinds', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('asset_outcome_kinds', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('asset_outcome_kinds', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('asset_outcome_kinds', 'read'::authz.list_verb)));

CREATE POLICY asset_property_values_scope_read ON asset_property_values AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('asset_property_values', 'read'::authz.list_verb)));

CREATE POLICY asset_property_values_scope_insert ON asset_property_values AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('asset_property_values', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('asset_property_values', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('assets', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('model_property_declarations', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedures', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('value_declarations', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('values', 'read'::authz.list_verb)));

CREATE POLICY asset_property_values_scope_update ON asset_property_values AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('asset_property_values', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('asset_property_values', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('asset_property_values', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('asset_property_values', 'read'::authz.list_verb)));

CREATE POLICY asset_uses_scope_read ON asset_uses AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('asset_uses', 'read'::authz.list_verb)));

CREATE POLICY asset_uses_scope_insert ON asset_uses AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('asset_uses', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('asset_uses', 'read'::authz.list_verb)));

CREATE POLICY asset_uses_scope_update ON asset_uses AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('asset_uses', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('asset_uses', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('asset_uses', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('asset_uses', 'read'::authz.list_verb)));

CREATE POLICY asset_value_inheritances_scope_read ON asset_value_inheritances AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('asset_value_inheritances', 'read'::authz.list_verb)));

CREATE POLICY asset_value_inheritances_scope_insert ON asset_value_inheritances AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('asset_value_inheritances', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('asset_value_inheritances', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('values', 'read'::authz.list_verb)));

CREATE POLICY asset_value_inheritances_scope_update ON asset_value_inheritances AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('asset_value_inheritances', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('asset_value_inheritances', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('asset_value_inheritances', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('asset_value_inheritances', 'read'::authz.list_verb)));

CREATE POLICY assets_scope_read ON assets AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('assets', 'read'::authz.list_verb)));

CREATE POLICY assets_scope_insert ON assets AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('assets', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('assets', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('asset_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('table_names', 'read'::authz.list_verb)));

CREATE POLICY assets_scope_update ON assets AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('assets', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('assets', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('assets', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('assets', 'read'::authz.list_verb)));

CREATE POLICY ball_mill_machine_models_scope_read ON ball_mill_machine_models AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('ball_mill_machine_models', 'read'::authz.list_verb)));

CREATE POLICY ball_mill_machine_models_scope_insert ON ball_mill_machine_models AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('ball_mill_machine_models', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('ball_mill_machine_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('physical_asset_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb)));

CREATE POLICY ball_mill_machine_models_scope_update ON ball_mill_machine_models AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('ball_mill_machine_models', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('ball_mill_machine_models', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('ball_mill_machine_models', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('ball_mill_machine_models', 'read'::authz.list_verb)));

CREATE POLICY ball_mill_machines_scope_read ON ball_mill_machines AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('ball_mill_machines', 'read'::authz.list_verb)));

CREATE POLICY ball_mill_machines_scope_insert ON ball_mill_machines AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('ball_mill_machines', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('ball_mill_machines', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('assets', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_ball_mill_machine_lots', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('physical_assets', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb)));

CREATE POLICY ball_mill_machines_scope_update ON ball_mill_machines AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('ball_mill_machines', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('ball_mill_machines', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('ball_mill_machines', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('ball_mill_machines', 'read'::authz.list_verb)));

CREATE POLICY ball_mill_procedure_templates_scope_read ON ball_mill_procedure_templates AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('ball_mill_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY ball_mill_procedure_templates_scope_insert ON ball_mill_procedure_templates AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('ball_mill_procedure_templates', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('ball_mill_procedure_templates', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('ball_mill_machine_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('bead_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_slots', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_templates', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('volumetric_container_models', 'read'::authz.list_verb)));

CREATE POLICY ball_mill_procedure_templates_scope_update ON ball_mill_procedure_templates AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('ball_mill_procedure_templates', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('ball_mill_procedure_templates', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('ball_mill_procedure_templates', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('ball_mill_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY ball_mill_procedures_scope_read ON ball_mill_procedures AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('ball_mill_procedures', 'read'::authz.list_verb)));

CREATE POLICY ball_mill_procedures_scope_insert ON ball_mill_procedures AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('ball_mill_procedures', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('ball_mill_procedures', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('ball_mill_procedure_templates', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedures', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb)));

CREATE POLICY ball_mill_procedures_scope_update ON ball_mill_procedures AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('ball_mill_procedures', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('ball_mill_procedures', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('ball_mill_procedures', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('ball_mill_procedures', 'read'::authz.list_verb)));

CREATE POLICY bead_models_scope_read ON bead_models AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('bead_models', 'read'::authz.list_verb)));

CREATE POLICY bead_models_scope_insert ON bead_models AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('bead_models', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('bead_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('physical_asset_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb)));

CREATE POLICY bead_models_scope_update ON bead_models AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('bead_models', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('bead_models', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('bead_models', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('bead_models', 'read'::authz.list_verb)));

CREATE POLICY brands_scope_read ON brands AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('brands', 'read'::authz.list_verb)));

CREATE POLICY brands_scope_insert ON brands AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('brands', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('brands', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('table_names', 'read'::authz.list_verb)));

CREATE POLICY brands_scope_update ON brands AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('brands', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('brands', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('brands', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('brands', 'read'::authz.list_verb)));

CREATE POLICY camera_models_scope_read ON camera_models AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('camera_models', 'read'::authz.list_verb)));

CREATE POLICY camera_models_scope_insert ON camera_models AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('camera_models', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('camera_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('physical_asset_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb)));

CREATE POLICY camera_models_scope_update ON camera_models AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('camera_models', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('camera_models', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('camera_models', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('camera_models', 'read'::authz.list_verb)));

CREATE POLICY cameras_scope_read ON cameras AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('cameras', 'read'::authz.list_verb)));

CREATE POLICY cameras_scope_insert ON cameras AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('cameras', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('cameras', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('assets', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_camera_lots', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('physical_assets', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb)));

CREATE POLICY cameras_scope_update ON cameras AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('cameras', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('cameras', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('cameras', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('cameras', 'read'::authz.list_verb)));

CREATE POLICY catalog_function_parameters_scope_read ON catalog_function_parameters AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('catalog_function_parameters', 'read'::authz.list_verb)));

CREATE POLICY catalog_function_parameters_scope_insert ON catalog_function_parameters AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('catalog_function_parameters', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('catalog_function_parameters', 'read'::authz.list_verb)));

CREATE POLICY catalog_function_parameters_scope_update ON catalog_function_parameters AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('catalog_function_parameters', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('catalog_function_parameters', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('catalog_function_parameters', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('catalog_function_parameters', 'read'::authz.list_verb)));

CREATE POLICY catalog_function_uses_scope_read ON catalog_function_uses AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('catalog_function_uses', 'read'::authz.list_verb)));

CREATE POLICY catalog_function_uses_scope_insert ON catalog_function_uses AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('catalog_function_uses', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('catalog_function_uses', 'read'::authz.list_verb)));

CREATE POLICY catalog_function_uses_scope_update ON catalog_function_uses AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('catalog_function_uses', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('catalog_function_uses', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('catalog_function_uses', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('catalog_function_uses', 'read'::authz.list_verb)));

CREATE POLICY catalog_functions_scope_read ON catalog_functions AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('catalog_functions', 'read'::authz.list_verb)));

CREATE POLICY catalog_functions_scope_insert ON catalog_functions AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('catalog_functions', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('catalog_functions', 'read'::authz.list_verb)));

CREATE POLICY catalog_functions_scope_update ON catalog_functions AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('catalog_functions', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('catalog_functions', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('catalog_functions', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('catalog_functions', 'read'::authz.list_verb)));

CREATE POLICY centrifuge_models_scope_read ON centrifuge_models AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('centrifuge_models', 'read'::authz.list_verb)));

CREATE POLICY centrifuge_models_scope_insert ON centrifuge_models AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('centrifuge_models', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('centrifuge_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('physical_asset_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb)));

CREATE POLICY centrifuge_models_scope_update ON centrifuge_models AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('centrifuge_models', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('centrifuge_models', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('centrifuge_models', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('centrifuge_models', 'read'::authz.list_verb)));

CREATE POLICY centrifuge_procedure_templates_scope_read ON centrifuge_procedure_templates AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('centrifuge_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY centrifuge_procedure_templates_scope_insert ON centrifuge_procedure_templates AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('centrifuge_procedure_templates', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('centrifuge_procedure_templates', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('centrifuge_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_slots', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_templates', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('volumetric_container_models', 'read'::authz.list_verb)));

CREATE POLICY centrifuge_procedure_templates_scope_update ON centrifuge_procedure_templates AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('centrifuge_procedure_templates', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('centrifuge_procedure_templates', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('centrifuge_procedure_templates', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('centrifuge_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY centrifuge_procedures_scope_read ON centrifuge_procedures AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('centrifuge_procedures', 'read'::authz.list_verb)));

CREATE POLICY centrifuge_procedures_scope_insert ON centrifuge_procedures AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('centrifuge_procedures', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('centrifuge_procedures', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('centrifuge_procedure_templates', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedures', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb)));

CREATE POLICY centrifuge_procedures_scope_update ON centrifuge_procedures AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('centrifuge_procedures', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('centrifuge_procedures', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('centrifuge_procedures', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('centrifuge_procedures', 'read'::authz.list_verb)));

CREATE POLICY centrifuges_scope_read ON centrifuges AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('centrifuges', 'read'::authz.list_verb)));

CREATE POLICY centrifuges_scope_insert ON centrifuges AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('centrifuges', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('centrifuges', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('assets', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_centrifuge_lots', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('physical_assets', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb)));

CREATE POLICY centrifuges_scope_update ON centrifuges AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('centrifuges', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('centrifuges', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('centrifuges', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('centrifuges', 'read'::authz.list_verb)));

CREATE POLICY clock_tolerances_scope_read ON clock_tolerances AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('clock_tolerances', 'read'::authz.list_verb)));

CREATE POLICY clock_tolerances_scope_insert ON clock_tolerances AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('clock_tolerances', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('clock_tolerances', 'read'::authz.list_verb)));

CREATE POLICY clock_tolerances_scope_update ON clock_tolerances AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('clock_tolerances', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('clock_tolerances', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('clock_tolerances', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('clock_tolerances', 'read'::authz.list_verb)));

CREATE POLICY commercial_ball_mill_machine_lots_scope_read ON commercial_ball_mill_machine_lots AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('commercial_ball_mill_machine_lots', 'read'::authz.list_verb)));

CREATE POLICY commercial_ball_mill_machine_lots_scope_insert ON commercial_ball_mill_machine_lots AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('commercial_ball_mill_machine_lots', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_ball_mill_machine_lots', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('asset_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('ball_mill_machine_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_ball_mill_machine_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_product_lots', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb)));

CREATE POLICY commercial_ball_mill_machine_lots_scope_update ON commercial_ball_mill_machine_lots AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('commercial_ball_mill_machine_lots', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_ball_mill_machine_lots', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('commercial_ball_mill_machine_lots', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_ball_mill_machine_lots', 'read'::authz.list_verb)));

CREATE POLICY commercial_ball_mill_machine_models_scope_read ON commercial_ball_mill_machine_models AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('commercial_ball_mill_machine_models', 'read'::authz.list_verb)));

CREATE POLICY commercial_ball_mill_machine_models_scope_insert ON commercial_ball_mill_machine_models AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('commercial_ball_mill_machine_models', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_ball_mill_machine_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('asset_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('ball_mill_machine_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_products', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb)));

CREATE POLICY commercial_ball_mill_machine_models_scope_update ON commercial_ball_mill_machine_models AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('commercial_ball_mill_machine_models', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_ball_mill_machine_models', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('commercial_ball_mill_machine_models', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_ball_mill_machine_models', 'read'::authz.list_verb)));

CREATE POLICY commercial_camera_lots_scope_read ON commercial_camera_lots AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('commercial_camera_lots', 'read'::authz.list_verb)));

CREATE POLICY commercial_camera_lots_scope_insert ON commercial_camera_lots AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('commercial_camera_lots', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_camera_lots', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('asset_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('camera_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_camera_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_product_lots', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb)));

CREATE POLICY commercial_camera_lots_scope_update ON commercial_camera_lots AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('commercial_camera_lots', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_camera_lots', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('commercial_camera_lots', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_camera_lots', 'read'::authz.list_verb)));

CREATE POLICY commercial_camera_models_scope_read ON commercial_camera_models AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('commercial_camera_models', 'read'::authz.list_verb)));

CREATE POLICY commercial_camera_models_scope_insert ON commercial_camera_models AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('commercial_camera_models', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_camera_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('asset_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('camera_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_products', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb)));

CREATE POLICY commercial_camera_models_scope_update ON commercial_camera_models AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('commercial_camera_models', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_camera_models', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('commercial_camera_models', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_camera_models', 'read'::authz.list_verb)));

CREATE POLICY commercial_centrifuge_lots_scope_read ON commercial_centrifuge_lots AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('commercial_centrifuge_lots', 'read'::authz.list_verb)));

CREATE POLICY commercial_centrifuge_lots_scope_insert ON commercial_centrifuge_lots AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('commercial_centrifuge_lots', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_centrifuge_lots', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('asset_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('centrifuge_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_centrifuge_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_product_lots', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb)));

CREATE POLICY commercial_centrifuge_lots_scope_update ON commercial_centrifuge_lots AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('commercial_centrifuge_lots', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_centrifuge_lots', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('commercial_centrifuge_lots', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_centrifuge_lots', 'read'::authz.list_verb)));

CREATE POLICY commercial_centrifuge_models_scope_read ON commercial_centrifuge_models AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('commercial_centrifuge_models', 'read'::authz.list_verb)));

CREATE POLICY commercial_centrifuge_models_scope_insert ON commercial_centrifuge_models AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('commercial_centrifuge_models', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_centrifuge_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('asset_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('centrifuge_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_products', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb)));

CREATE POLICY commercial_centrifuge_models_scope_update ON commercial_centrifuge_models AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('commercial_centrifuge_models', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_centrifuge_models', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('commercial_centrifuge_models', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_centrifuge_models', 'read'::authz.list_verb)));

CREATE POLICY commercial_freeze_dryer_lots_scope_read ON commercial_freeze_dryer_lots AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('commercial_freeze_dryer_lots', 'read'::authz.list_verb)));

CREATE POLICY commercial_freeze_dryer_lots_scope_insert ON commercial_freeze_dryer_lots AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('commercial_freeze_dryer_lots', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_freeze_dryer_lots', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('asset_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_freeze_dryer_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_product_lots', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('freeze_dryer_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb)));

CREATE POLICY commercial_freeze_dryer_lots_scope_update ON commercial_freeze_dryer_lots AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('commercial_freeze_dryer_lots', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_freeze_dryer_lots', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('commercial_freeze_dryer_lots', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_freeze_dryer_lots', 'read'::authz.list_verb)));

CREATE POLICY commercial_freeze_dryer_models_scope_read ON commercial_freeze_dryer_models AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('commercial_freeze_dryer_models', 'read'::authz.list_verb)));

CREATE POLICY commercial_freeze_dryer_models_scope_insert ON commercial_freeze_dryer_models AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('commercial_freeze_dryer_models', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_freeze_dryer_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('asset_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_products', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('freeze_dryer_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb)));

CREATE POLICY commercial_freeze_dryer_models_scope_update ON commercial_freeze_dryer_models AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('commercial_freeze_dryer_models', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_freeze_dryer_models', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('commercial_freeze_dryer_models', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_freeze_dryer_models', 'read'::authz.list_verb)));

CREATE POLICY commercial_freezer_lots_scope_read ON commercial_freezer_lots AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('commercial_freezer_lots', 'read'::authz.list_verb)));

CREATE POLICY commercial_freezer_lots_scope_insert ON commercial_freezer_lots AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('commercial_freezer_lots', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_freezer_lots', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('asset_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_freezer_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_product_lots', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('freezer_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb)));

CREATE POLICY commercial_freezer_lots_scope_update ON commercial_freezer_lots AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('commercial_freezer_lots', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_freezer_lots', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('commercial_freezer_lots', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_freezer_lots', 'read'::authz.list_verb)));

CREATE POLICY commercial_freezer_models_scope_read ON commercial_freezer_models AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('commercial_freezer_models', 'read'::authz.list_verb)));

CREATE POLICY commercial_freezer_models_scope_insert ON commercial_freezer_models AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('commercial_freezer_models', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_freezer_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('asset_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_products', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('freezer_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb)));

CREATE POLICY commercial_freezer_models_scope_update ON commercial_freezer_models AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('commercial_freezer_models', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_freezer_models', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('commercial_freezer_models', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_freezer_models', 'read'::authz.list_verb)));

CREATE POLICY commercial_geopositioning_device_lots_scope_read ON commercial_geopositioning_device_lots AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('commercial_geopositioning_device_lots', 'read'::authz.list_verb)));

CREATE POLICY commercial_geopositioning_device_lots_scope_insert ON commercial_geopositioning_device_lots AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('commercial_geopositioning_device_lots', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_geopositioning_device_lots', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('asset_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_geopositioning_device_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_product_lots', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('geopositioning_device_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb)));

CREATE POLICY commercial_geopositioning_device_lots_scope_update ON commercial_geopositioning_device_lots AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('commercial_geopositioning_device_lots', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_geopositioning_device_lots', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('commercial_geopositioning_device_lots', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_geopositioning_device_lots', 'read'::authz.list_verb)));

CREATE POLICY commercial_geopositioning_device_models_scope_read ON commercial_geopositioning_device_models AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('commercial_geopositioning_device_models', 'read'::authz.list_verb)));

CREATE POLICY commercial_geopositioning_device_models_scope_insert ON commercial_geopositioning_device_models AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('commercial_geopositioning_device_models', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_geopositioning_device_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('asset_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_products', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('geopositioning_device_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb)));

CREATE POLICY commercial_geopositioning_device_models_scope_update ON commercial_geopositioning_device_models AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('commercial_geopositioning_device_models', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_geopositioning_device_models', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('commercial_geopositioning_device_models', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_geopositioning_device_models', 'read'::authz.list_verb)));

CREATE POLICY commercial_marker_lots_scope_read ON commercial_marker_lots AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('commercial_marker_lots', 'read'::authz.list_verb)));

CREATE POLICY commercial_marker_lots_scope_insert ON commercial_marker_lots AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('commercial_marker_lots', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_marker_lots', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('asset_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_marker_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_product_lots', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('marker_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb)));

CREATE POLICY commercial_marker_lots_scope_update ON commercial_marker_lots AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('commercial_marker_lots', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_marker_lots', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('commercial_marker_lots', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_marker_lots', 'read'::authz.list_verb)));

CREATE POLICY commercial_marker_models_scope_read ON commercial_marker_models AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('commercial_marker_models', 'read'::authz.list_verb)));

CREATE POLICY commercial_marker_models_scope_insert ON commercial_marker_models AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('commercial_marker_models', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_marker_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('asset_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_products', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('marker_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb)));

CREATE POLICY commercial_marker_models_scope_update ON commercial_marker_models AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('commercial_marker_models', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_marker_models', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('commercial_marker_models', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_marker_models', 'read'::authz.list_verb)));

CREATE POLICY commercial_mass_spectrometer_lots_scope_read ON commercial_mass_spectrometer_lots AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('commercial_mass_spectrometer_lots', 'read'::authz.list_verb)));

CREATE POLICY commercial_mass_spectrometer_lots_scope_insert ON commercial_mass_spectrometer_lots AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('commercial_mass_spectrometer_lots', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_mass_spectrometer_lots', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('asset_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_mass_spectrometer_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_product_lots', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('mass_spectrometer_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb)));

CREATE POLICY commercial_mass_spectrometer_lots_scope_update ON commercial_mass_spectrometer_lots AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('commercial_mass_spectrometer_lots', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_mass_spectrometer_lots', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('commercial_mass_spectrometer_lots', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_mass_spectrometer_lots', 'read'::authz.list_verb)));

CREATE POLICY commercial_mass_spectrometer_models_scope_read ON commercial_mass_spectrometer_models AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('commercial_mass_spectrometer_models', 'read'::authz.list_verb)));

CREATE POLICY commercial_mass_spectrometer_models_scope_insert ON commercial_mass_spectrometer_models AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('commercial_mass_spectrometer_models', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_mass_spectrometer_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('asset_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_products', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('mass_spectrometer_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb)));

CREATE POLICY commercial_mass_spectrometer_models_scope_update ON commercial_mass_spectrometer_models AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('commercial_mass_spectrometer_models', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_mass_spectrometer_models', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('commercial_mass_spectrometer_models', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_mass_spectrometer_models', 'read'::authz.list_verb)));

CREATE POLICY commercial_personal_protective_equipment_lots_scope_read ON commercial_personal_protective_equipment_lots AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('commercial_personal_protective_equipment_lots', 'read'::authz.list_verb)));

CREATE POLICY commercial_personal_protective_equipment_lots_scope_insert ON commercial_personal_protective_equipment_lots AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('commercial_personal_protective_equipment_lots', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_personal_protective_equipment_lots', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('asset_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_personal_protective_equipment_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_product_lots', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('personal_protective_equipment_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb)));

CREATE POLICY commercial_personal_protective_equipment_lots_scope_update ON commercial_personal_protective_equipment_lots AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('commercial_personal_protective_equipment_lots', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_personal_protective_equipment_lots', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('commercial_personal_protective_equipment_lots', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_personal_protective_equipment_lots', 'read'::authz.list_verb)));

CREATE POLICY commercial_personal_protective_equipment_models_scope_read ON commercial_personal_protective_equipment_models AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('commercial_personal_protective_equipment_models', 'read'::authz.list_verb)));

CREATE POLICY commercial_personal_protective_equipment_models_scope_insert ON commercial_personal_protective_equipment_models AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('commercial_personal_protective_equipment_models', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_personal_protective_equipment_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('asset_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_products', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('personal_protective_equipment_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb)));

CREATE POLICY commercial_personal_protective_equipment_models_scope_update ON commercial_personal_protective_equipment_models AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('commercial_personal_protective_equipment_models', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_personal_protective_equipment_models', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('commercial_personal_protective_equipment_models', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_personal_protective_equipment_models', 'read'::authz.list_verb)));

CREATE POLICY commercial_phone_device_lots_scope_read ON commercial_phone_device_lots AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('commercial_phone_device_lots', 'read'::authz.list_verb)));

CREATE POLICY commercial_phone_device_lots_scope_insert ON commercial_phone_device_lots AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('commercial_phone_device_lots', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_phone_device_lots', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_camera_lots', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_geopositioning_device_lots', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb)));

CREATE POLICY commercial_phone_device_lots_scope_update ON commercial_phone_device_lots AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('commercial_phone_device_lots', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_phone_device_lots', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('commercial_phone_device_lots', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_phone_device_lots', 'read'::authz.list_verb)));

CREATE POLICY commercial_phone_device_models_scope_read ON commercial_phone_device_models AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('commercial_phone_device_models', 'read'::authz.list_verb)));

CREATE POLICY commercial_phone_device_models_scope_insert ON commercial_phone_device_models AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('commercial_phone_device_models', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_phone_device_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_camera_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_geopositioning_device_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb)));

CREATE POLICY commercial_phone_device_models_scope_update ON commercial_phone_device_models AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('commercial_phone_device_models', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_phone_device_models', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('commercial_phone_device_models', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_phone_device_models', 'read'::authz.list_verb)));

CREATE POLICY commercial_pipette_tip_lots_scope_read ON commercial_pipette_tip_lots AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('commercial_pipette_tip_lots', 'read'::authz.list_verb)));

CREATE POLICY commercial_pipette_tip_lots_scope_insert ON commercial_pipette_tip_lots AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('commercial_pipette_tip_lots', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_pipette_tip_lots', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('asset_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_pipette_tip_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_product_lots', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('pipette_tip_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb)));

CREATE POLICY commercial_pipette_tip_lots_scope_update ON commercial_pipette_tip_lots AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('commercial_pipette_tip_lots', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_pipette_tip_lots', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('commercial_pipette_tip_lots', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_pipette_tip_lots', 'read'::authz.list_verb)));

CREATE POLICY commercial_pipette_tip_models_scope_read ON commercial_pipette_tip_models AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('commercial_pipette_tip_models', 'read'::authz.list_verb)));

CREATE POLICY commercial_pipette_tip_models_scope_insert ON commercial_pipette_tip_models AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('commercial_pipette_tip_models', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_pipette_tip_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('asset_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_products', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('pipette_tip_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb)));

CREATE POLICY commercial_pipette_tip_models_scope_update ON commercial_pipette_tip_models AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('commercial_pipette_tip_models', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_pipette_tip_models', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('commercial_pipette_tip_models', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_pipette_tip_models', 'read'::authz.list_verb)));

CREATE POLICY commercial_product_lots_scope_read ON commercial_product_lots AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('commercial_product_lots', 'read'::authz.list_verb)));

CREATE POLICY commercial_product_lots_scope_insert ON commercial_product_lots AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('commercial_product_lots', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_product_lots', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('asset_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_products', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('physical_asset_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb)));

CREATE POLICY commercial_product_lots_scope_update ON commercial_product_lots AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('commercial_product_lots', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_product_lots', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('commercial_product_lots', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_product_lots', 'read'::authz.list_verb)));

CREATE POLICY commercial_products_scope_read ON commercial_products AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('commercial_products', 'read'::authz.list_verb)));

CREATE POLICY commercial_products_scope_insert ON commercial_products AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('commercial_products', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_products', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('asset_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('brands', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb)));

CREATE POLICY commercial_products_scope_update ON commercial_products AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('commercial_products', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_products', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('commercial_products', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_products', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('brands', 'read'::authz.list_verb)));

CREATE POLICY commercial_volume_measuring_device_lots_scope_read ON commercial_volume_measuring_device_lots AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('commercial_volume_measuring_device_lots', 'read'::authz.list_verb)));

CREATE POLICY commercial_volume_measuring_device_lots_scope_insert ON commercial_volume_measuring_device_lots AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('commercial_volume_measuring_device_lots', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_volume_measuring_device_lots', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('asset_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_product_lots', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_volume_measuring_device_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('volume_measuring_device_models', 'read'::authz.list_verb)));

CREATE POLICY commercial_volume_measuring_device_lots_scope_update ON commercial_volume_measuring_device_lots AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('commercial_volume_measuring_device_lots', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_volume_measuring_device_lots', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('commercial_volume_measuring_device_lots', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_volume_measuring_device_lots', 'read'::authz.list_verb)));

CREATE POLICY commercial_volume_measuring_device_models_scope_read ON commercial_volume_measuring_device_models AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('commercial_volume_measuring_device_models', 'read'::authz.list_verb)));

CREATE POLICY commercial_volume_measuring_device_models_scope_insert ON commercial_volume_measuring_device_models AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('commercial_volume_measuring_device_models', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_volume_measuring_device_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('asset_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_products', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('volume_measuring_device_models', 'read'::authz.list_verb)));

CREATE POLICY commercial_volume_measuring_device_models_scope_update ON commercial_volume_measuring_device_models AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('commercial_volume_measuring_device_models', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_volume_measuring_device_models', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('commercial_volume_measuring_device_models', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_volume_measuring_device_models', 'read'::authz.list_verb)));

CREATE POLICY commercial_weighing_device_lots_scope_read ON commercial_weighing_device_lots AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('commercial_weighing_device_lots', 'read'::authz.list_verb)));

CREATE POLICY commercial_weighing_device_lots_scope_insert ON commercial_weighing_device_lots AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('commercial_weighing_device_lots', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_weighing_device_lots', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('asset_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_product_lots', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_weighing_device_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('weighing_device_models', 'read'::authz.list_verb)));

CREATE POLICY commercial_weighing_device_lots_scope_update ON commercial_weighing_device_lots AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('commercial_weighing_device_lots', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_weighing_device_lots', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('commercial_weighing_device_lots', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_weighing_device_lots', 'read'::authz.list_verb)));

CREATE POLICY commercial_weighing_device_models_scope_read ON commercial_weighing_device_models AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('commercial_weighing_device_models', 'read'::authz.list_verb)));

CREATE POLICY commercial_weighing_device_models_scope_insert ON commercial_weighing_device_models AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('commercial_weighing_device_models', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_weighing_device_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('asset_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_products', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('weighing_device_models', 'read'::authz.list_verb)));

CREATE POLICY commercial_weighing_device_models_scope_update ON commercial_weighing_device_models AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('commercial_weighing_device_models', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_weighing_device_models', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('commercial_weighing_device_models', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_weighing_device_models', 'read'::authz.list_verb)));

CREATE POLICY container_compatibility_rules_scope_read ON container_compatibility_rules AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('container_compatibility_rules', 'read'::authz.list_verb)));

CREATE POLICY container_compatibility_rules_scope_insert ON container_compatibility_rules AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('container_compatibility_rules', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('container_compatibility_rules', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('asset_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('container_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('physical_asset_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('table_names', 'read'::authz.list_verb)));

CREATE POLICY container_compatibility_rules_scope_update ON container_compatibility_rules AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('container_compatibility_rules', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('container_compatibility_rules', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('container_compatibility_rules', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('container_compatibility_rules', 'read'::authz.list_verb)));

CREATE POLICY container_models_scope_read ON container_models AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('container_models', 'read'::authz.list_verb)));

CREATE POLICY container_models_scope_insert ON container_models AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('container_models', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('container_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('physical_asset_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb)));

CREATE POLICY container_models_scope_update ON container_models AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('container_models', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('container_models', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('container_models', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('container_models', 'read'::authz.list_verb)));

CREATE POLICY container_occupancies_scope_read ON container_occupancies AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('container_occupancies', 'read'::authz.list_verb)));

CREATE POLICY container_occupancies_scope_insert ON container_occupancies AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('container_occupancies', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('container_occupancies', 'read'::authz.list_verb)));

CREATE POLICY container_occupancies_scope_update ON container_occupancies AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('container_occupancies', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('container_occupancies', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('container_occupancies', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('container_occupancies', 'read'::authz.list_verb)));

CREATE POLICY container_sealer_models_scope_read ON container_sealer_models AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('container_sealer_models', 'read'::authz.list_verb)));

CREATE POLICY container_sealer_models_scope_insert ON container_sealer_models AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('container_sealer_models', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('container_sealer_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('physical_asset_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb)));

CREATE POLICY container_sealer_models_scope_update ON container_sealer_models AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('container_sealer_models', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('container_sealer_models', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('container_sealer_models', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('container_sealer_models', 'read'::authz.list_verb)));

CREATE POLICY container_sealing_procedure_templates_scope_read ON container_sealing_procedure_templates AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('container_sealing_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY container_sealing_procedure_templates_scope_insert ON container_sealing_procedure_templates AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('container_sealing_procedure_templates', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('container_sealing_procedure_templates', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('container_sealer_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_slots', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_templates', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('volumetric_container_models', 'read'::authz.list_verb)));

CREATE POLICY container_sealing_procedure_templates_scope_update ON container_sealing_procedure_templates AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('container_sealing_procedure_templates', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('container_sealing_procedure_templates', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('container_sealing_procedure_templates', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('container_sealing_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY container_sealing_procedures_scope_read ON container_sealing_procedures AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('container_sealing_procedures', 'read'::authz.list_verb)));

CREATE POLICY container_sealing_procedures_scope_insert ON container_sealing_procedures AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('container_sealing_procedures', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('container_sealing_procedures', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('container_sealing_procedure_templates', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedures', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb)));

CREATE POLICY container_sealing_procedures_scope_update ON container_sealing_procedures AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('container_sealing_procedures', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('container_sealing_procedures', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('container_sealing_procedures', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('container_sealing_procedures', 'read'::authz.list_verb)));

CREATE POLICY containers_scope_read ON containers AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('containers', 'read'::authz.list_verb)));

CREATE POLICY containers_scope_insert ON containers AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('containers', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('containers', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('assets', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('container_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('physical_assets', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb)));

CREATE POLICY containers_scope_update ON containers AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('containers', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('containers', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('containers', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('containers', 'read'::authz.list_verb)));

CREATE POLICY coolant_models_scope_read ON coolant_models AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('coolant_models', 'read'::authz.list_verb)));

CREATE POLICY coolant_models_scope_insert ON coolant_models AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('coolant_models', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('coolant_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('physical_asset_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb)));

CREATE POLICY coolant_models_scope_update ON coolant_models AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('coolant_models', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('coolant_models', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('coolant_models', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('coolant_models', 'read'::authz.list_verb)));

CREATE POLICY decision_kinds_scope_read ON decision_kinds AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('decision_kinds', 'read'::authz.list_verb)));

CREATE POLICY decision_kinds_scope_insert ON decision_kinds AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('decision_kinds', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('decision_kinds', 'read'::authz.list_verb)));

CREATE POLICY decision_kinds_scope_update ON decision_kinds AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('decision_kinds', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('decision_kinds', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('decision_kinds', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('decision_kinds', 'read'::authz.list_verb)));

CREATE POLICY declaration_choices_scope_read ON declaration_choices AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('declaration_choices', 'read'::authz.list_verb)));

CREATE POLICY declaration_choices_scope_insert ON declaration_choices AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('declaration_choices', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('declaration_choices', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('value_declarations', 'read'::authz.list_verb)));

CREATE POLICY declaration_choices_scope_update ON declaration_choices AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('declaration_choices', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('declaration_choices', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('declaration_choices', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('declaration_choices', 'read'::authz.list_verb)));

CREATE POLICY digital_asset_models_scope_read ON digital_asset_models AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('digital_asset_models', 'read'::authz.list_verb)));

CREATE POLICY digital_asset_models_scope_insert ON digital_asset_models AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('digital_asset_models', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('digital_asset_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('asset_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb)));

CREATE POLICY digital_asset_models_scope_update ON digital_asset_models AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('digital_asset_models', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('digital_asset_models', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('digital_asset_models', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('digital_asset_models', 'read'::authz.list_verb)));

CREATE POLICY digital_assets_scope_read ON digital_assets AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('digital_assets', 'read'::authz.list_verb)));

CREATE POLICY digital_assets_scope_insert ON digital_assets AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('digital_assets', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('digital_assets', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('assets', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('connetto_file_attachments', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('digital_asset_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb)));

CREATE POLICY digital_assets_scope_update ON digital_assets AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('digital_assets', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('digital_assets', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('digital_assets', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('digital_assets', 'read'::authz.list_verb)));

CREATE POLICY disposal_procedure_templates_scope_read ON disposal_procedure_templates AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('disposal_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY disposal_procedure_templates_scope_insert ON disposal_procedure_templates AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('disposal_procedure_templates', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('disposal_procedure_templates', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('physical_asset_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_slots', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_templates', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb)));

CREATE POLICY disposal_procedure_templates_scope_update ON disposal_procedure_templates AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('disposal_procedure_templates', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('disposal_procedure_templates', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('disposal_procedure_templates', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('disposal_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY disposal_procedures_scope_read ON disposal_procedures AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('disposal_procedures', 'read'::authz.list_verb)));

CREATE POLICY disposal_procedures_scope_insert ON disposal_procedures AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('disposal_procedures', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('disposal_procedures', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('disposal_procedure_templates', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedures', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb)));

CREATE POLICY disposal_procedures_scope_update ON disposal_procedures AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('disposal_procedures', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('disposal_procedures', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('disposal_procedures', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('disposal_procedures', 'read'::authz.list_verb)));

CREATE POLICY drawing_materials_scope_read ON drawing_materials AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('drawing_materials', 'read'::authz.list_verb)));

CREATE POLICY drawing_materials_scope_insert ON drawing_materials AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('drawing_materials', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('drawing_materials', 'read'::authz.list_verb)));

CREATE POLICY drawing_materials_scope_update ON drawing_materials AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('drawing_materials', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('drawing_materials', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('drawing_materials', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('drawing_materials', 'read'::authz.list_verb)));

CREATE POLICY drawing_pose_requests_scope_read ON drawing_pose_requests AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('drawing_pose_requests', 'read'::authz.list_verb)));

CREATE POLICY drawing_pose_requests_scope_insert ON drawing_pose_requests AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('drawing_pose_requests', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('drawing_pose_requests', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('asset_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('organizations', 'read'::authz.list_verb)));

CREATE POLICY drawing_pose_requests_scope_update ON drawing_pose_requests AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('drawing_pose_requests', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('drawing_pose_requests', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('drawing_pose_requests', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('drawing_pose_requests', 'read'::authz.list_verb)));

CREATE POLICY drawing_poses_scope_read ON drawing_poses AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('drawing_poses', 'read'::authz.list_verb)));

CREATE POLICY drawing_poses_scope_insert ON drawing_poses AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('drawing_poses', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('drawing_poses', 'read'::authz.list_verb)));

CREATE POLICY drawing_poses_scope_update ON drawing_poses AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('drawing_poses', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('drawing_poses', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('drawing_poses', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('drawing_poses', 'read'::authz.list_verb)));

CREATE POLICY drawing_views_scope_read ON drawing_views AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('drawing_views', 'read'::authz.list_verb)));

CREATE POLICY drawing_views_scope_insert ON drawing_views AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('drawing_views', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('drawing_views', 'read'::authz.list_verb)));

CREATE POLICY drawing_views_scope_update ON drawing_views AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('drawing_views', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('drawing_views', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('drawing_views', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('drawing_views', 'read'::authz.list_verb)));

CREATE POLICY drawings_scope_read ON drawings AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('drawings', 'read'::authz.list_verb)));

CREATE POLICY drawings_scope_insert ON drawings AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('drawings', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('drawings', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('table_names', 'read'::authz.list_verb)));

CREATE POLICY drawings_scope_update ON drawings AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('drawings', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('drawings', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('drawings', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('drawings', 'read'::authz.list_verb)));

CREATE POLICY fractioning_procedure_templates_scope_read ON fractioning_procedure_templates AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('fractioning_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY fractioning_procedure_templates_scope_insert ON fractioning_procedure_templates AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('fractioning_procedure_templates', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('fractioning_procedure_templates', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_slots', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_templates', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('sample_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('volumetric_container_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('weighing_device_models', 'read'::authz.list_verb)));

CREATE POLICY fractioning_procedure_templates_scope_update ON fractioning_procedure_templates AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('fractioning_procedure_templates', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('fractioning_procedure_templates', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('fractioning_procedure_templates', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('fractioning_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY fractioning_procedures_scope_read ON fractioning_procedures AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('fractioning_procedures', 'read'::authz.list_verb)));

CREATE POLICY fractioning_procedures_scope_insert ON fractioning_procedures AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('fractioning_procedures', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('fractioning_procedures', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('fractioning_procedure_templates', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedures', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb)));

CREATE POLICY fractioning_procedures_scope_update ON fractioning_procedures AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('fractioning_procedures', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('fractioning_procedures', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('fractioning_procedures', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('fractioning_procedures', 'read'::authz.list_verb)));

CREATE POLICY freeze_dryer_models_scope_read ON freeze_dryer_models AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('freeze_dryer_models', 'read'::authz.list_verb)));

CREATE POLICY freeze_dryer_models_scope_insert ON freeze_dryer_models AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('freeze_dryer_models', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('freeze_dryer_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('physical_asset_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb)));

CREATE POLICY freeze_dryer_models_scope_update ON freeze_dryer_models AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('freeze_dryer_models', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('freeze_dryer_models', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('freeze_dryer_models', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('freeze_dryer_models', 'read'::authz.list_verb)));

CREATE POLICY freeze_dryers_scope_read ON freeze_dryers AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('freeze_dryers', 'read'::authz.list_verb)));

CREATE POLICY freeze_dryers_scope_insert ON freeze_dryers AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('freeze_dryers', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('freeze_dryers', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('assets', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_freeze_dryer_lots', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('physical_assets', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb)));

CREATE POLICY freeze_dryers_scope_update ON freeze_dryers AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('freeze_dryers', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('freeze_dryers', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('freeze_dryers', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('freeze_dryers', 'read'::authz.list_verb)));

CREATE POLICY freeze_drying_procedure_templates_scope_read ON freeze_drying_procedure_templates AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('freeze_drying_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY freeze_drying_procedure_templates_scope_insert ON freeze_drying_procedure_templates AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('freeze_drying_procedure_templates', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('freeze_drying_procedure_templates', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('freeze_dryer_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_slots', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_templates', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('volumetric_container_models', 'read'::authz.list_verb)));

CREATE POLICY freeze_drying_procedure_templates_scope_update ON freeze_drying_procedure_templates AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('freeze_drying_procedure_templates', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('freeze_drying_procedure_templates', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('freeze_drying_procedure_templates', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('freeze_drying_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY freeze_drying_procedures_scope_read ON freeze_drying_procedures AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('freeze_drying_procedures', 'read'::authz.list_verb)));

CREATE POLICY freeze_drying_procedures_scope_insert ON freeze_drying_procedures AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('freeze_drying_procedures', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('freeze_drying_procedures', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('freeze_drying_procedure_templates', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedures', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb)));

CREATE POLICY freeze_drying_procedures_scope_update ON freeze_drying_procedures AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('freeze_drying_procedures', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('freeze_drying_procedures', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('freeze_drying_procedures', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('freeze_drying_procedures', 'read'::authz.list_verb)));

CREATE POLICY freezer_models_scope_read ON freezer_models AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('freezer_models', 'read'::authz.list_verb)));

CREATE POLICY freezer_models_scope_insert ON freezer_models AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('freezer_models', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('freezer_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('physical_asset_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb)));

CREATE POLICY freezer_models_scope_update ON freezer_models AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('freezer_models', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('freezer_models', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('freezer_models', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('freezer_models', 'read'::authz.list_verb)));

CREATE POLICY freezers_scope_read ON freezers AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('freezers', 'read'::authz.list_verb)));

CREATE POLICY freezers_scope_insert ON freezers AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('freezers', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('freezers', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('assets', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_freezer_lots', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('physical_assets', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb)));

CREATE POLICY freezers_scope_update ON freezers AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('freezers', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('freezers', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('freezers', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('freezers', 'read'::authz.list_verb)));

CREATE POLICY freezing_procedure_templates_scope_read ON freezing_procedure_templates AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('freezing_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY freezing_procedure_templates_scope_insert ON freezing_procedure_templates AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('freezing_procedure_templates', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('freezing_procedure_templates', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('freezer_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_slots', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_templates', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('volumetric_container_models', 'read'::authz.list_verb)));

CREATE POLICY freezing_procedure_templates_scope_update ON freezing_procedure_templates AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('freezing_procedure_templates', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('freezing_procedure_templates', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('freezing_procedure_templates', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('freezing_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY freezing_procedures_scope_read ON freezing_procedures AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('freezing_procedures', 'read'::authz.list_verb)));

CREATE POLICY freezing_procedures_scope_insert ON freezing_procedures AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('freezing_procedures', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('freezing_procedures', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('freezing_procedure_templates', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedures', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb)));

CREATE POLICY freezing_procedures_scope_update ON freezing_procedures AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('freezing_procedures', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('freezing_procedures', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('freezing_procedures', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('freezing_procedures', 'read'::authz.list_verb)));

CREATE POLICY geolocation_methods_scope_read ON geolocation_methods AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('geolocation_methods', 'read'::authz.list_verb)));

CREATE POLICY geolocation_methods_scope_insert ON geolocation_methods AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('geolocation_methods', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('geolocation_methods', 'read'::authz.list_verb)));

CREATE POLICY geolocation_methods_scope_update ON geolocation_methods AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('geolocation_methods', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('geolocation_methods', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('geolocation_methods', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('geolocation_methods', 'read'::authz.list_verb)));

CREATE POLICY geopositioning_device_models_scope_read ON geopositioning_device_models AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('geopositioning_device_models', 'read'::authz.list_verb)));

CREATE POLICY geopositioning_device_models_scope_insert ON geopositioning_device_models AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('geopositioning_device_models', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('geopositioning_device_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('physical_asset_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb)));

CREATE POLICY geopositioning_device_models_scope_update ON geopositioning_device_models AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('geopositioning_device_models', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('geopositioning_device_models', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('geopositioning_device_models', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('geopositioning_device_models', 'read'::authz.list_verb)));

CREATE POLICY geopositioning_devices_scope_read ON geopositioning_devices AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('geopositioning_devices', 'read'::authz.list_verb)));

CREATE POLICY geopositioning_devices_scope_insert ON geopositioning_devices AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('geopositioning_devices', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('geopositioning_devices', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('assets', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_geopositioning_device_lots', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('physical_assets', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb)));

CREATE POLICY geopositioning_devices_scope_update ON geopositioning_devices AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('geopositioning_devices', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('geopositioning_devices', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('geopositioning_devices', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('geopositioning_devices', 'read'::authz.list_verb)));

CREATE POLICY geopositioning_procedure_templates_scope_read ON geopositioning_procedure_templates AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('geopositioning_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY geopositioning_procedure_templates_scope_insert ON geopositioning_procedure_templates AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('geopositioning_procedure_templates', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('geopositioning_procedure_templates', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('geopositioning_device_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('physical_asset_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_slots', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_templates', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb)));

CREATE POLICY geopositioning_procedure_templates_scope_update ON geopositioning_procedure_templates AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('geopositioning_procedure_templates', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('geopositioning_procedure_templates', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('geopositioning_procedure_templates', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('geopositioning_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY geopositioning_procedures_scope_read ON geopositioning_procedures AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('geopositioning_procedures', 'read'::authz.list_verb)));

CREATE POLICY geopositioning_procedures_scope_insert ON geopositioning_procedures AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('geopositioning_procedures', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('geopositioning_procedures', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('geolocation_methods', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('geopositioning_procedure_templates', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedures', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb)));

CREATE POLICY geopositioning_procedures_scope_update ON geopositioning_procedures AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('geopositioning_procedures', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('geopositioning_procedures', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('geopositioning_procedures', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('geopositioning_procedures', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('geolocation_methods', 'read'::authz.list_verb)));

CREATE POLICY harvesting_procedure_templates_scope_read ON harvesting_procedure_templates AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('harvesting_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY harvesting_procedure_templates_scope_insert ON harvesting_procedure_templates AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('harvesting_procedure_templates', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('harvesting_procedure_templates', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('asset_model_ancestors', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_slots', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_templates', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('sample_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('sample_source_models', 'read'::authz.list_verb)));

CREATE POLICY harvesting_procedure_templates_scope_update ON harvesting_procedure_templates AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('harvesting_procedure_templates', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('harvesting_procedure_templates', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('harvesting_procedure_templates', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('harvesting_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY harvesting_procedures_scope_read ON harvesting_procedures AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('harvesting_procedures', 'read'::authz.list_verb)));

CREATE POLICY harvesting_procedures_scope_insert ON harvesting_procedures AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('harvesting_procedures', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('harvesting_procedures', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('harvesting_procedure_templates', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedures', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb)));

CREATE POLICY harvesting_procedures_scope_update ON harvesting_procedures AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('harvesting_procedures', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('harvesting_procedures', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('harvesting_procedures', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('harvesting_procedures', 'read'::authz.list_verb)));

CREATE POLICY json_nesting_bounds_scope_read ON json_nesting_bounds AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('json_nesting_bounds', 'read'::authz.list_verb)));

CREATE POLICY json_nesting_bounds_scope_insert ON json_nesting_bounds AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('json_nesting_bounds', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('json_nesting_bounds', 'read'::authz.list_verb)));

CREATE POLICY json_nesting_bounds_scope_update ON json_nesting_bounds AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('json_nesting_bounds', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('json_nesting_bounds', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('json_nesting_bounds', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('json_nesting_bounds', 'read'::authz.list_verb)));

CREATE POLICY marker_models_scope_read ON marker_models AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('marker_models', 'read'::authz.list_verb)));

CREATE POLICY marker_models_scope_insert ON marker_models AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('marker_models', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('marker_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('physical_asset_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb)));

CREATE POLICY marker_models_scope_update ON marker_models AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('marker_models', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('marker_models', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('marker_models', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('marker_models', 'read'::authz.list_verb)));

CREATE POLICY markers_scope_read ON markers AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('markers', 'read'::authz.list_verb)));

CREATE POLICY markers_scope_insert ON markers AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('markers', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('markers', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('assets', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('marker_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('physical_assets', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb)));

CREATE POLICY markers_scope_update ON markers AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('markers', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('markers', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('markers', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('markers', 'read'::authz.list_verb)));

CREATE POLICY mass_spectrometer_models_scope_read ON mass_spectrometer_models AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('mass_spectrometer_models', 'read'::authz.list_verb)));

CREATE POLICY mass_spectrometer_models_scope_insert ON mass_spectrometer_models AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('mass_spectrometer_models', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('mass_spectrometer_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('physical_asset_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb)));

CREATE POLICY mass_spectrometer_models_scope_update ON mass_spectrometer_models AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('mass_spectrometer_models', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('mass_spectrometer_models', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('mass_spectrometer_models', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('mass_spectrometer_models', 'read'::authz.list_verb)));

CREATE POLICY mass_spectrometers_scope_read ON mass_spectrometers AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('mass_spectrometers', 'read'::authz.list_verb)));

CREATE POLICY mass_spectrometers_scope_insert ON mass_spectrometers AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('mass_spectrometers', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('mass_spectrometers', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('assets', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_mass_spectrometer_lots', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('physical_assets', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb)));

CREATE POLICY mass_spectrometers_scope_update ON mass_spectrometers AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('mass_spectrometers', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('mass_spectrometers', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('mass_spectrometers', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('mass_spectrometers', 'read'::authz.list_verb)));

CREATE POLICY model_property_declarations_scope_read ON model_property_declarations AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('model_property_declarations', 'read'::authz.list_verb)));

CREATE POLICY model_property_declarations_scope_insert ON model_property_declarations AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('model_property_declarations', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('model_property_declarations', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('asset_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('value_declarations', 'read'::authz.list_verb)));

CREATE POLICY model_property_declarations_scope_update ON model_property_declarations AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('model_property_declarations', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('model_property_declarations', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('model_property_declarations', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('model_property_declarations', 'read'::authz.list_verb)));

CREATE POLICY model_property_values_scope_read ON model_property_values AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('model_property_values', 'read'::authz.list_verb)));

CREATE POLICY model_property_values_scope_insert ON model_property_values AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('model_property_values', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('model_property_values', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('asset_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('model_property_declarations', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('value_declarations', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('values', 'read'::authz.list_verb)));

CREATE POLICY model_property_values_scope_update ON model_property_values AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('model_property_values', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('model_property_values', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('model_property_values', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('model_property_values', 'read'::authz.list_verb)));

CREATE POLICY move_exits_scope_read ON move_exits AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('move_exits', 'read'::authz.list_verb)));

CREATE POLICY move_exits_scope_insert ON move_exits AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('move_exits', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('move_exits', 'read'::authz.list_verb)));

CREATE POLICY move_exits_scope_update ON move_exits AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('move_exits', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('move_exits', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('move_exits', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('move_exits', 'read'::authz.list_verb)));

CREATE POLICY origin_presences_scope_read ON origin_presences AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('origin_presences', 'read'::authz.list_verb)));

CREATE POLICY origin_presences_scope_insert ON origin_presences AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('origin_presences', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('origin_presences', 'read'::authz.list_verb)));

CREATE POLICY origin_presences_scope_update ON origin_presences AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('origin_presences', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('origin_presences', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('origin_presences', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('origin_presences', 'read'::authz.list_verb)));

CREATE POLICY packaging_models_scope_read ON packaging_models AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('packaging_models', 'read'::authz.list_verb)));

CREATE POLICY packaging_models_scope_insert ON packaging_models AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('packaging_models', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('packaging_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('physical_asset_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb)));

CREATE POLICY packaging_models_scope_update ON packaging_models AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('packaging_models', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('packaging_models', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('packaging_models', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('packaging_models', 'read'::authz.list_verb)));

CREATE POLICY packaging_procedure_templates_scope_read ON packaging_procedure_templates AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('packaging_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY packaging_procedure_templates_scope_insert ON packaging_procedure_templates AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('packaging_procedure_templates', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('packaging_procedure_templates', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('packaging_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_slots', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_templates', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('sample_models', 'read'::authz.list_verb)));

CREATE POLICY packaging_procedure_templates_scope_update ON packaging_procedure_templates AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('packaging_procedure_templates', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('packaging_procedure_templates', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('packaging_procedure_templates', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('packaging_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY packaging_procedures_scope_read ON packaging_procedures AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('packaging_procedures', 'read'::authz.list_verb)));

CREATE POLICY packaging_procedures_scope_insert ON packaging_procedures AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('packaging_procedures', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('packaging_procedures', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('packaging_procedure_templates', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedures', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb)));

CREATE POLICY packaging_procedures_scope_update ON packaging_procedures AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('packaging_procedures', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('packaging_procedures', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('packaging_procedures', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('packaging_procedures', 'read'::authz.list_verb)));

CREATE POLICY panel_models_scope_read ON panel_models AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('panel_models', 'read'::authz.list_verb)));

CREATE POLICY panel_models_scope_insert ON panel_models AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('panel_models', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('panel_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('physical_asset_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb)));

CREATE POLICY panel_models_scope_update ON panel_models AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('panel_models', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('panel_models', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('panel_models', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('panel_models', 'read'::authz.list_verb)));

CREATE POLICY panels_scope_read ON panels AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('panels', 'read'::authz.list_verb)));

CREATE POLICY panels_scope_insert ON panels AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('panels', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('panels', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('assets', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('panel_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('physical_assets', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb)));

CREATE POLICY panels_scope_update ON panels AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('panels', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('panels', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('panels', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('panels', 'read'::authz.list_verb)));

CREATE POLICY parameter_value_kinds_scope_read ON parameter_value_kinds AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('parameter_value_kinds', 'read'::authz.list_verb)));

CREATE POLICY parameter_value_kinds_scope_insert ON parameter_value_kinds AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('parameter_value_kinds', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('parameter_value_kinds', 'read'::authz.list_verb)));

CREATE POLICY parameter_value_kinds_scope_update ON parameter_value_kinds AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('parameter_value_kinds', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('parameter_value_kinds', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('parameter_value_kinds', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('parameter_value_kinds', 'read'::authz.list_verb)));

CREATE POLICY personal_protective_equipment_models_scope_read ON personal_protective_equipment_models AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('personal_protective_equipment_models', 'read'::authz.list_verb)));

CREATE POLICY personal_protective_equipment_models_scope_insert ON personal_protective_equipment_models AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('personal_protective_equipment_models', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('personal_protective_equipment_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('physical_asset_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb)));

CREATE POLICY personal_protective_equipment_models_scope_update ON personal_protective_equipment_models AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('personal_protective_equipment_models', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('personal_protective_equipment_models', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('personal_protective_equipment_models', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('personal_protective_equipment_models', 'read'::authz.list_verb)));

CREATE POLICY personal_protective_equipments_scope_read ON personal_protective_equipments AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('personal_protective_equipments', 'read'::authz.list_verb)));

CREATE POLICY personal_protective_equipments_scope_insert ON personal_protective_equipments AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('personal_protective_equipments', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('personal_protective_equipments', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('assets', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('personal_protective_equipment_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('physical_assets', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb)));

CREATE POLICY personal_protective_equipments_scope_update ON personal_protective_equipments AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('personal_protective_equipments', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('personal_protective_equipments', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('personal_protective_equipments', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('personal_protective_equipments', 'read'::authz.list_verb)));

CREATE POLICY phone_device_models_scope_read ON phone_device_models AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('phone_device_models', 'read'::authz.list_verb)));

CREATE POLICY phone_device_models_scope_insert ON phone_device_models AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('phone_device_models', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('phone_device_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('camera_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('geopositioning_device_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb)));

CREATE POLICY phone_device_models_scope_update ON phone_device_models AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('phone_device_models', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('phone_device_models', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('phone_device_models', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('phone_device_models', 'read'::authz.list_verb)));

CREATE POLICY phone_devices_scope_read ON phone_devices AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('phone_devices', 'read'::authz.list_verb)));

CREATE POLICY phone_devices_scope_insert ON phone_devices AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('phone_devices', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('phone_devices', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('assets', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('cameras', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('commercial_phone_device_lots', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('geopositioning_devices', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb)));

CREATE POLICY phone_devices_scope_update ON phone_devices AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('phone_devices', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('phone_devices', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('phone_devices', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('phone_devices', 'read'::authz.list_verb)));

CREATE POLICY photograph_models_scope_read ON photograph_models AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('photograph_models', 'read'::authz.list_verb)));

CREATE POLICY photograph_models_scope_insert ON photograph_models AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('photograph_models', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('photograph_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('digital_asset_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb)));

CREATE POLICY photograph_models_scope_update ON photograph_models AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('photograph_models', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('photograph_models', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('photograph_models', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('photograph_models', 'read'::authz.list_verb)));

CREATE POLICY photograph_procedure_templates_scope_read ON photograph_procedure_templates AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('photograph_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY photograph_procedure_templates_scope_insert ON photograph_procedure_templates AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('photograph_procedure_templates', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('photograph_procedure_templates', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('camera_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('photograph_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('physical_asset_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_slots', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_templates', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb)));

CREATE POLICY photograph_procedure_templates_scope_update ON photograph_procedure_templates AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('photograph_procedure_templates', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('photograph_procedure_templates', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('photograph_procedure_templates', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('photograph_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY photograph_procedures_scope_read ON photograph_procedures AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('photograph_procedures', 'read'::authz.list_verb)));

CREATE POLICY photograph_procedures_scope_insert ON photograph_procedures AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('photograph_procedures', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('photograph_procedures', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('photograph_procedure_templates', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedures', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb)));

CREATE POLICY photograph_procedures_scope_update ON photograph_procedures AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('photograph_procedures', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('photograph_procedures', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('photograph_procedures', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('photograph_procedures', 'read'::authz.list_verb)));

CREATE POLICY photographs_scope_read ON photographs AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('photographs', 'read'::authz.list_verb)));

CREATE POLICY photographs_scope_insert ON photographs AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('photographs', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('photographs', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('assets', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('digital_assets', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('photograph_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb)));

CREATE POLICY photographs_scope_update ON photographs AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('photographs', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('photographs', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('photographs', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('photographs', 'read'::authz.list_verb)));

CREATE POLICY physical_asset_models_scope_read ON physical_asset_models AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('physical_asset_models', 'read'::authz.list_verb)));

CREATE POLICY physical_asset_models_scope_insert ON physical_asset_models AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('physical_asset_models', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('physical_asset_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('asset_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb)));

CREATE POLICY physical_asset_models_scope_update ON physical_asset_models AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('physical_asset_models', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('physical_asset_models', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('physical_asset_models', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('physical_asset_models', 'read'::authz.list_verb)));

CREATE POLICY physical_assets_scope_read ON physical_assets AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('physical_assets', 'read'::authz.list_verb)));

CREATE POLICY physical_assets_scope_insert ON physical_assets AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('physical_assets', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('physical_assets', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('assets', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('physical_asset_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb)));

CREATE POLICY physical_assets_scope_update ON physical_assets AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('physical_assets', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('physical_assets', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('physical_assets', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('physical_assets', 'read'::authz.list_verb)));

CREATE POLICY pipette_tip_models_scope_read ON pipette_tip_models AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('pipette_tip_models', 'read'::authz.list_verb)));

CREATE POLICY pipette_tip_models_scope_insert ON pipette_tip_models AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('pipette_tip_models', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('pipette_tip_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('physical_asset_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb)));

CREATE POLICY pipette_tip_models_scope_update ON pipette_tip_models AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('pipette_tip_models', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('pipette_tip_models', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('pipette_tip_models', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('pipette_tip_models', 'read'::authz.list_verb)));

CREATE POLICY pipette_tips_scope_read ON pipette_tips AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('pipette_tips', 'read'::authz.list_verb)));

CREATE POLICY pipette_tips_scope_insert ON pipette_tips AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('pipette_tips', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('pipette_tips', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('assets', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('physical_assets', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('pipette_tip_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb)));

CREATE POLICY pipette_tips_scope_update ON pipette_tips AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('pipette_tips', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('pipette_tips', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('pipette_tips', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('pipette_tips', 'read'::authz.list_verb)));

CREATE POLICY pouring_procedure_templates_scope_read ON pouring_procedure_templates AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('pouring_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY pouring_procedure_templates_scope_insert ON pouring_procedure_templates AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('pouring_procedure_templates', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('pouring_procedure_templates', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_slots', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_templates', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('sample_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('volume_measuring_device_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('volumetric_container_models', 'read'::authz.list_verb)));

CREATE POLICY pouring_procedure_templates_scope_update ON pouring_procedure_templates AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('pouring_procedure_templates', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('pouring_procedure_templates', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('pouring_procedure_templates', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('pouring_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY pouring_procedures_scope_read ON pouring_procedures AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('pouring_procedures', 'read'::authz.list_verb)));

CREATE POLICY pouring_procedures_scope_insert ON pouring_procedures AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('pouring_procedures', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('pouring_procedures', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('pouring_procedure_templates', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedures', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb)));

CREATE POLICY pouring_procedures_scope_update ON pouring_procedures AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('pouring_procedures', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('pouring_procedures', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('pouring_procedures', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('pouring_procedures', 'read'::authz.list_verb)));

CREATE POLICY procedure_assets_scope_read ON procedure_assets AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_assets', 'read'::authz.list_verb)));

CREATE POLICY procedure_assets_scope_insert ON procedure_assets AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('procedure_assets', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_assets', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('asset_model_ancestors', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('asset_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('assets', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_slots', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedures', 'read'::authz.list_verb)));

CREATE POLICY procedure_assets_scope_update ON procedure_assets AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_assets', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_assets', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('procedure_assets', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_assets', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('asset_model_ancestors', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('asset_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('assets', 'read'::authz.list_verb)));

CREATE POLICY procedure_assets_scope_delete ON procedure_assets AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_assets', 'delete'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_assets', 'read'::authz.list_verb)));

CREATE POLICY procedure_bound_values_scope_read ON procedure_bound_values AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_bound_values', 'read'::authz.list_verb)));

CREATE POLICY procedure_bound_values_scope_insert ON procedure_bound_values AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('procedure_bound_values', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_bound_values', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('app_installations', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedures', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('users', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('value_declarations', 'read'::authz.list_verb)));

CREATE POLICY procedure_bound_values_scope_update ON procedure_bound_values AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_bound_values', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_bound_values', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('procedure_bound_values', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_bound_values', 'read'::authz.list_verb)));

CREATE POLICY procedure_branch_decisions_scope_read ON procedure_branch_decisions AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_branch_decisions', 'read'::authz.list_verb)));

CREATE POLICY procedure_branch_decisions_scope_insert ON procedure_branch_decisions AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('procedure_branch_decisions', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_branch_decisions', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_decisions', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_step_alternatives', 'read'::authz.list_verb)));

CREATE POLICY procedure_branch_decisions_scope_update ON procedure_branch_decisions AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_branch_decisions', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_branch_decisions', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('procedure_branch_decisions', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_branch_decisions', 'read'::authz.list_verb)));

CREATE POLICY procedure_decision_evaluation_inputs_scope_read ON procedure_decision_evaluation_inputs AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_decision_evaluation_inputs', 'read'::authz.list_verb)));

CREATE POLICY procedure_decision_evaluation_inputs_scope_insert ON procedure_decision_evaluation_inputs AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('procedure_decision_evaluation_inputs', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_decision_evaluation_inputs', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_decision_evaluations', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('value_declarations', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('values', 'read'::authz.list_verb)));

CREATE POLICY procedure_decision_evaluation_inputs_scope_update ON procedure_decision_evaluation_inputs AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_decision_evaluation_inputs', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_decision_evaluation_inputs', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('procedure_decision_evaluation_inputs', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_decision_evaluation_inputs', 'read'::authz.list_verb)));

CREATE POLICY procedure_decision_evaluations_scope_read ON procedure_decision_evaluations AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_decision_evaluations', 'read'::authz.list_verb)));

CREATE POLICY procedure_decision_evaluations_scope_insert ON procedure_decision_evaluations AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('procedure_decision_evaluations', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_decision_evaluations', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('app_installations', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('asset_outcome_kinds', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_decisions', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_step_alternatives', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('users', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('values', 'read'::authz.list_verb)));

CREATE POLICY procedure_decision_evaluations_scope_update ON procedure_decision_evaluations AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_decision_evaluations', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_decision_evaluations', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('procedure_decision_evaluations', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_decision_evaluations', 'read'::authz.list_verb)));

CREATE POLICY procedure_decision_inputs_scope_read ON procedure_decision_inputs AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_decision_inputs', 'read'::authz.list_verb)));

CREATE POLICY procedure_decision_inputs_scope_insert ON procedure_decision_inputs AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('procedure_decision_inputs', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_decision_inputs', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_decisions', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('value_declarations', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('values', 'read'::authz.list_verb)));

CREATE POLICY procedure_decision_inputs_scope_update ON procedure_decision_inputs AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_decision_inputs', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_decision_inputs', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('procedure_decision_inputs', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_decision_inputs', 'read'::authz.list_verb)));

CREATE POLICY procedure_decisions_scope_read ON procedure_decisions AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_decisions', 'read'::authz.list_verb)));

CREATE POLICY procedure_decisions_scope_insert ON procedure_decisions AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('procedure_decisions', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_decisions', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('app_installations', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('asset_collection_elements', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('assets', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('decision_kinds', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_steps', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedures', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('users', 'read'::authz.list_verb)));

CREATE POLICY procedure_decisions_scope_update ON procedure_decisions AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_decisions', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_decisions', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('procedure_decisions', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_decisions', 'read'::authz.list_verb)));

CREATE POLICY procedure_failure_decisions_scope_read ON procedure_failure_decisions AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_failure_decisions', 'read'::authz.list_verb)));

CREATE POLICY procedure_failure_decisions_scope_insert ON procedure_failure_decisions AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('procedure_failure_decisions', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_failure_decisions', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_decisions', 'read'::authz.list_verb)));

CREATE POLICY procedure_failure_decisions_scope_update ON procedure_failure_decisions AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_failure_decisions', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_failure_decisions', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('procedure_failure_decisions', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_failure_decisions', 'read'::authz.list_verb)));

CREATE POLICY procedure_load_samples_scope_read ON procedure_load_samples AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_load_samples', 'read'::authz.list_verb)));

CREATE POLICY procedure_load_samples_scope_insert ON procedure_load_samples AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('procedure_load_samples', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_load_samples', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('asset_collection_elements', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb)));

CREATE POLICY procedure_load_samples_scope_update ON procedure_load_samples AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_load_samples', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_load_samples', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('procedure_load_samples', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_load_samples', 'read'::authz.list_verb)));

CREATE POLICY procedure_loop_decisions_scope_read ON procedure_loop_decisions AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_loop_decisions', 'read'::authz.list_verb)));

CREATE POLICY procedure_loop_decisions_scope_insert ON procedure_loop_decisions AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('procedure_loop_decisions', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_loop_decisions', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('asset_outcome_kinds', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_decisions', 'read'::authz.list_verb)));

CREATE POLICY procedure_loop_decisions_scope_update ON procedure_loop_decisions AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_loop_decisions', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_loop_decisions', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('procedure_loop_decisions', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_loop_decisions', 'read'::authz.list_verb)));

CREATE POLICY procedure_origin_deviations_scope_read ON procedure_origin_deviations AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_origin_deviations', 'read'::authz.list_verb)));

CREATE POLICY procedure_origin_deviations_scope_insert ON procedure_origin_deviations AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('procedure_origin_deviations', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_origin_deviations', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_origin_requirements', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('users', 'read'::authz.list_verb)));

CREATE POLICY procedure_origin_deviations_scope_update ON procedure_origin_deviations AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_origin_deviations', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_origin_deviations', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('procedure_origin_deviations', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_origin_deviations', 'read'::authz.list_verb)));

CREATE POLICY procedure_origin_flags_scope_read ON procedure_origin_flags AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_origin_flags', 'read'::authz.list_verb)));

CREATE POLICY procedure_origin_flags_scope_insert ON procedure_origin_flags AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('procedure_origin_flags', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_origin_flags', 'read'::authz.list_verb)));

CREATE POLICY procedure_origin_flags_scope_update ON procedure_origin_flags AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_origin_flags', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_origin_flags', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('procedure_origin_flags', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_origin_flags', 'read'::authz.list_verb)));

CREATE POLICY procedure_parameter_values_scope_read ON procedure_parameter_values AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_parameter_values', 'read'::authz.list_verb)));

CREATE POLICY procedure_parameter_values_scope_insert ON procedure_parameter_values AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('procedure_parameter_values', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_parameter_values', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_parameters', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedures', 'read'::authz.list_verb)));

CREATE POLICY procedure_parameter_values_scope_update ON procedure_parameter_values AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_parameter_values', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_parameter_values', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('procedure_parameter_values', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_parameter_values', 'read'::authz.list_verb)));

CREATE POLICY procedure_parameter_values_scope_delete ON procedure_parameter_values AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_parameter_values', 'delete'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_parameter_values', 'read'::authz.list_verb)));

CREATE POLICY procedure_skip_decisions_scope_read ON procedure_skip_decisions AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_skip_decisions', 'read'::authz.list_verb)));

CREATE POLICY procedure_skip_decisions_scope_insert ON procedure_skip_decisions AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('procedure_skip_decisions', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_skip_decisions', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_decisions', 'read'::authz.list_verb)));

CREATE POLICY procedure_skip_decisions_scope_update ON procedure_skip_decisions AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_skip_decisions', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_skip_decisions', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('procedure_skip_decisions', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_skip_decisions', 'read'::authz.list_verb)));

CREATE POLICY procedure_statuses_scope_read ON procedure_statuses AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_statuses', 'read'::authz.list_verb)));

CREATE POLICY procedure_statuses_scope_insert ON procedure_statuses AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('procedure_statuses', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_statuses', 'read'::authz.list_verb)));

CREATE POLICY procedure_statuses_scope_update ON procedure_statuses AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_statuses', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_statuses', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('procedure_statuses', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_statuses', 'read'::authz.list_verb)));

CREATE POLICY procedure_step_stop_samples_scope_read ON procedure_step_stop_samples AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_step_stop_samples', 'read'::authz.list_verb)));

CREATE POLICY procedure_step_stop_samples_scope_insert ON procedure_step_stop_samples AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('procedure_step_stop_samples', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_step_stop_samples', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('asset_collection_elements', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_step_stops', 'read'::authz.list_verb)));

CREATE POLICY procedure_step_stop_samples_scope_update ON procedure_step_stop_samples AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_step_stop_samples', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_step_stop_samples', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('procedure_step_stop_samples', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_step_stop_samples', 'read'::authz.list_verb)));

CREATE POLICY procedure_step_stops_scope_read ON procedure_step_stops AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_step_stops', 'read'::authz.list_verb)));

CREATE POLICY procedure_step_stops_scope_insert ON procedure_step_stops AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('procedure_step_stops', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_step_stops', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('app_installations', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_steps', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedures', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('stop_kinds', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('users', 'read'::authz.list_verb)));

CREATE POLICY procedure_step_stops_scope_update ON procedure_step_stops AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_step_stops', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_step_stops', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('procedure_step_stops', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_step_stops', 'read'::authz.list_verb)));

CREATE POLICY procedure_stop_reversals_scope_read ON procedure_stop_reversals AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_stop_reversals', 'read'::authz.list_verb)));

CREATE POLICY procedure_stop_reversals_scope_insert ON procedure_stop_reversals AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('procedure_stop_reversals', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_stop_reversals', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('app_installations', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_step_stop_samples', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('users', 'read'::authz.list_verb)));

CREATE POLICY procedure_stop_reversals_scope_update ON procedure_stop_reversals AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_stop_reversals', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_stop_reversals', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('procedure_stop_reversals', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_stop_reversals', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_argument_values_scope_read ON procedure_template_argument_values AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_template_argument_values', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_argument_values_scope_insert ON procedure_template_argument_values AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('procedure_template_argument_values', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_argument_values', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_step_alternatives', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_templates', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('value_declarations', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('values', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_argument_values_scope_update ON procedure_template_argument_values AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_template_argument_values', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_argument_values', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('procedure_template_argument_values', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_argument_values', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_call_bindings_scope_read ON procedure_template_call_bindings AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_template_call_bindings', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_call_bindings_scope_insert ON procedure_template_call_bindings AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('procedure_template_call_bindings', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_call_bindings', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('asset_model_ancestors', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('declaration_choices', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_step_alternatives', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_steps', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_variables', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_templates', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('slot_role_pairs', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('value_declarations', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_call_bindings_scope_update ON procedure_template_call_bindings AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_template_call_bindings', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_call_bindings', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('procedure_template_call_bindings', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_call_bindings', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('declaration_choices', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_step_alternatives', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_steps', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_variables', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('slot_role_pairs', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('value_declarations', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_call_bindings_scope_delete ON procedure_template_call_bindings AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_template_call_bindings', 'delete'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_call_bindings', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_constraint_argument_values_scope_read ON procedure_template_constraint_argument_values AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_template_constraint_argument_values', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_constraint_argument_values_scope_insert ON procedure_template_constraint_argument_values AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('procedure_template_constraint_argument_values', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_constraint_argument_values', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('catalog_function_parameters', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_constraint_arguments', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_constraints', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_templates', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('values', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_constraint_argument_values_scope_update ON procedure_template_constraint_argument_values AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_template_constraint_argument_values', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_constraint_argument_values', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('procedure_template_constraint_argument_values', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_constraint_argument_values', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_constraint_arguments_scope_read ON procedure_template_constraint_arguments AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_template_constraint_arguments', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_constraint_arguments_scope_insert ON procedure_template_constraint_arguments AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('procedure_template_constraint_arguments', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_constraint_arguments', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_constraints', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_templates', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('value_declarations', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_constraint_arguments_scope_update ON procedure_template_constraint_arguments AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_template_constraint_arguments', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_constraint_arguments', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('procedure_template_constraint_arguments', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_constraint_arguments', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_constraint_arguments_scope_delete ON procedure_template_constraint_arguments AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_template_constraint_arguments', 'delete'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_constraint_arguments', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_constraints_scope_read ON procedure_template_constraints AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_template_constraints', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_constraints_scope_insert ON procedure_template_constraints AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('procedure_template_constraints', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_constraints', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('catalog_functions', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_constraints_scope_update ON procedure_template_constraints AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_template_constraints', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_constraints', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('procedure_template_constraints', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_constraints', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_constraints_scope_delete ON procedure_template_constraints AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_template_constraints', 'delete'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_constraints', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_derived_arguments_scope_read ON procedure_template_derived_arguments AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_template_derived_arguments', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_derived_arguments_scope_insert ON procedure_template_derived_arguments AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('procedure_template_derived_arguments', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_derived_arguments', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('catalog_function_parameters', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_derived_variables', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_templates', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('value_declarations', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_derived_arguments_scope_update ON procedure_template_derived_arguments AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_template_derived_arguments', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_derived_arguments', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('procedure_template_derived_arguments', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_derived_arguments', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_derived_arguments_scope_delete ON procedure_template_derived_arguments AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_template_derived_arguments', 'delete'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_derived_arguments', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_derived_variables_scope_read ON procedure_template_derived_variables AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_template_derived_variables', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_derived_variables_scope_insert ON procedure_template_derived_variables AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('procedure_template_derived_variables', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_derived_variables', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('catalog_functions', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_variables', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_templates', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('value_declarations', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_derived_variables_scope_update ON procedure_template_derived_variables AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_template_derived_variables', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_derived_variables', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('procedure_template_derived_variables', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_derived_variables', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_derived_variables_scope_delete ON procedure_template_derived_variables AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_template_derived_variables', 'delete'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_derived_variables', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_origin_condition_arguments_scope_read ON procedure_template_origin_condition_arguments AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_template_origin_condition_arguments', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_origin_condition_arguments_scope_insert ON procedure_template_origin_condition_arguments AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('procedure_template_origin_condition_arguments', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_origin_condition_arguments', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('catalog_function_parameters', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_origin_conditions', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_templates', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('value_declarations', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_origin_condition_arguments_scope_update ON procedure_template_origin_condition_arguments AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_template_origin_condition_arguments', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_origin_condition_arguments', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('procedure_template_origin_condition_arguments', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_origin_condition_arguments', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_origin_condition_arguments_scope_delete ON procedure_template_origin_condition_arguments AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_template_origin_condition_arguments', 'delete'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_origin_condition_arguments', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_origin_condition_values_scope_read ON procedure_template_origin_condition_values AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_template_origin_condition_values', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_origin_condition_values_scope_insert ON procedure_template_origin_condition_values AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('procedure_template_origin_condition_values', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_origin_condition_values', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('catalog_function_parameters', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_origin_condition_arguments', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_origin_conditions', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_templates', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('values', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_origin_condition_values_scope_update ON procedure_template_origin_condition_values AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_template_origin_condition_values', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_origin_condition_values', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('procedure_template_origin_condition_values', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_origin_condition_values', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_origin_conditions_scope_read ON procedure_template_origin_conditions AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_template_origin_conditions', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_origin_conditions_scope_insert ON procedure_template_origin_conditions AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('procedure_template_origin_conditions', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_origin_conditions', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('catalog_functions', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_origin_requirements', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_origin_conditions_scope_update ON procedure_template_origin_conditions AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_template_origin_conditions', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_origin_conditions', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('procedure_template_origin_conditions', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_origin_conditions', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_origin_conditions_scope_delete ON procedure_template_origin_conditions AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_template_origin_conditions', 'delete'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_origin_conditions', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_origin_requirements_scope_read ON procedure_template_origin_requirements AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_template_origin_requirements', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_origin_requirements_scope_insert ON procedure_template_origin_requirements AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('procedure_template_origin_requirements', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_origin_requirements', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('origin_presences', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_variables', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_templates', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('range_enforcements', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('value_declarations', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_origin_requirements_scope_update ON procedure_template_origin_requirements AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_template_origin_requirements', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_origin_requirements', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('procedure_template_origin_requirements', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_origin_requirements', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_origin_requirements_scope_delete ON procedure_template_origin_requirements AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_template_origin_requirements', 'delete'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_origin_requirements', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_parameters_scope_read ON procedure_template_parameters AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_template_parameters', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_parameters_scope_insert ON procedure_template_parameters AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('procedure_template_parameters', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_parameters', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('parameter_value_kinds', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_templates', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('quantity_kinds', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('range_enforcements', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_parameters_scope_update ON procedure_template_parameters AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_template_parameters', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_parameters', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('procedure_template_parameters', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_parameters', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('parameter_value_kinds', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('quantity_kinds', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('range_enforcements', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_parameters_scope_delete ON procedure_template_parameters AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_template_parameters', 'delete'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_parameters', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_property_variables_scope_read ON procedure_template_property_variables AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_template_property_variables', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_property_variables_scope_insert ON procedure_template_property_variables AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('procedure_template_property_variables', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_property_variables', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('asset_model_ancestors', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('model_property_declarations', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_variables', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_templates', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('value_declarations', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_property_variables_scope_update ON procedure_template_property_variables AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_template_property_variables', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_property_variables', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('procedure_template_property_variables', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_property_variables', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_property_variables_scope_delete ON procedure_template_property_variables AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_template_property_variables', 'delete'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_property_variables', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_rule_number_pairs_scope_read ON procedure_template_rule_number_pairs AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_template_rule_number_pairs', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_rule_number_pairs_scope_insert ON procedure_template_rule_number_pairs AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('procedure_template_rule_number_pairs', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_rule_number_pairs', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_rule_reads', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_rule_number_pairs_scope_update ON procedure_template_rule_number_pairs AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_template_rule_number_pairs', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_rule_number_pairs', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('procedure_template_rule_number_pairs', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_rule_number_pairs', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_rule_number_pairs_scope_delete ON procedure_template_rule_number_pairs AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_template_rule_number_pairs', 'delete'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_rule_number_pairs', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_rule_reads_scope_read ON procedure_template_rule_reads AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_template_rule_reads', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_rule_reads_scope_insert ON procedure_template_rule_reads AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('procedure_template_rule_reads', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_rule_reads', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_rules', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_rule_reads_scope_update ON procedure_template_rule_reads AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_template_rule_reads', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_rule_reads', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('procedure_template_rule_reads', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_rule_reads', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_rule_reads_scope_delete ON procedure_template_rule_reads AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_template_rule_reads', 'delete'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_rule_reads', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_rules_scope_read ON procedure_template_rules AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_template_rules', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_rules_scope_insert ON procedure_template_rules AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('procedure_template_rules', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_rules', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_rules_scope_update ON procedure_template_rules AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_template_rules', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_rules', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('procedure_template_rules', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_rules', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_rules_scope_delete ON procedure_template_rules AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_template_rules', 'delete'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_rules', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_slot_bindings_scope_read ON procedure_template_slot_bindings AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_template_slot_bindings', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_slot_bindings_scope_insert ON procedure_template_slot_bindings AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('procedure_template_slot_bindings', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_slot_bindings', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('asset_model_ancestors', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_slots', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_step_alternatives', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_templates', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('slot_role_pairs', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_slot_bindings_scope_update ON procedure_template_slot_bindings AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_template_slot_bindings', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_slot_bindings', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('procedure_template_slot_bindings', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_slot_bindings', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_slot_bindings_scope_delete ON procedure_template_slot_bindings AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_template_slot_bindings', 'delete'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_slot_bindings', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_slots_scope_read ON procedure_template_slots AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_template_slots', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_slots_scope_insert ON procedure_template_slots AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('procedure_template_slots', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_slots', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('asset_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_templates', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('slot_roles', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_slots_scope_update ON procedure_template_slots AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_template_slots', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_slots', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('procedure_template_slots', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_slots', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('asset_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('slot_roles', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_slots_scope_delete ON procedure_template_slots AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_template_slots', 'delete'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_slots', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_statements_scope_read ON procedure_template_statements AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_template_statements', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_statements_scope_insert ON procedure_template_statements AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('procedure_template_statements', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_statements', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_steps', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_templates', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('statement_actions', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('step_cases', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_statements_scope_update ON procedure_template_statements AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_template_statements', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_statements', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('procedure_template_statements', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_statements', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_statements_scope_delete ON procedure_template_statements AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_template_statements', 'delete'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_statements', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_states_scope_read ON procedure_template_states AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_template_states', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_states_scope_insert ON procedure_template_states AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('procedure_template_states', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_states', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_states_scope_update ON procedure_template_states AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_template_states', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_states', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('procedure_template_states', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_states', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_step_alternatives_scope_read ON procedure_template_step_alternatives AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_template_step_alternatives', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_step_alternatives_scope_insert ON procedure_template_step_alternatives AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('procedure_template_step_alternatives', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_step_alternatives', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_rules', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_steps', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_step_alternatives_scope_update ON procedure_template_step_alternatives AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_template_step_alternatives', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_step_alternatives', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('procedure_template_step_alternatives', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_step_alternatives', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_step_alternatives_scope_delete ON procedure_template_step_alternatives AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_template_step_alternatives', 'delete'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_step_alternatives', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_step_edges_scope_read ON procedure_template_step_edges AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_template_step_edges', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_step_edges_scope_insert ON procedure_template_step_edges AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('procedure_template_step_edges', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_step_edges', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_steps', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_step_edges_scope_update ON procedure_template_step_edges AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_template_step_edges', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_step_edges', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('procedure_template_step_edges', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_step_edges', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_step_edges_scope_delete ON procedure_template_step_edges AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_template_step_edges', 'delete'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_step_edges', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_step_parameters_scope_read ON procedure_template_step_parameters AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_template_step_parameters', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_step_parameters_scope_insert ON procedure_template_step_parameters AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('procedure_template_step_parameters', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_step_parameters', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_parameters', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_step_alternatives', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_step_parameters_scope_update ON procedure_template_step_parameters AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_template_step_parameters', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_step_parameters', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('procedure_template_step_parameters', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_step_parameters', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_step_parameters_scope_delete ON procedure_template_step_parameters AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_template_step_parameters', 'delete'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_step_parameters', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_step_time_limits_scope_read ON procedure_template_step_time_limits AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_template_step_time_limits', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_step_time_limits_scope_insert ON procedure_template_step_time_limits AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('procedure_template_step_time_limits', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_step_time_limits', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_steps', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_templates', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('value_declarations', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_step_time_limits_scope_update ON procedure_template_step_time_limits AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_template_step_time_limits', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_step_time_limits', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('procedure_template_step_time_limits', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_step_time_limits', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('value_declarations', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_step_time_limits_scope_delete ON procedure_template_step_time_limits AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_template_step_time_limits', 'delete'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_step_time_limits', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_steps_scope_read ON procedure_template_steps AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_template_steps', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_steps_scope_insert ON procedure_template_steps AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('procedure_template_steps', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_steps', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_rules', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_slots', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_templates', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('value_declarations', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_steps_scope_update ON procedure_template_steps AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_template_steps', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_steps', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('procedure_template_steps', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_steps', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_slots', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_steps_scope_delete ON procedure_template_steps AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_template_steps', 'delete'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_steps', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_variables_scope_read ON procedure_template_variables AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_template_variables', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_variables_scope_insert ON procedure_template_variables AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('procedure_template_variables', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_variables', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_templates', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('value_declarations', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('variable_directions', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_variables_scope_update ON procedure_template_variables AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_template_variables', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_variables', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('procedure_template_variables', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_variables', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('value_declarations', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('variable_directions', 'read'::authz.list_verb)));

CREATE POLICY procedure_templates_scope_read ON procedure_templates AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY procedure_templates_scope_insert ON procedure_templates AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('procedure_templates', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_templates', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_states', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('table_name_ancestors', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('table_names', 'read'::authz.list_verb)));

CREATE POLICY procedure_templates_scope_update ON procedure_templates AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_templates', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_templates', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('procedure_templates', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_templates', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('asset_model_ancestors', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('catalog_function_parameters', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('catalog_functions', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('declaration_choices', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_argument_values', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_call_bindings', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_constraint_argument_values', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_constraint_arguments', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_constraints', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_derived_arguments', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_derived_variables', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_origin_condition_arguments', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_origin_condition_values', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_origin_conditions', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_origin_requirements', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_parameters', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_property_variables', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_rule_number_pairs', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_rule_reads', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_rules', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_slot_bindings', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_slots', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_statements', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_states', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_step_alternatives', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_step_edges', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_step_time_limits', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_steps', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_variables', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('slot_role_pairs', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('step_cases', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('table_name_ancestors', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('value_declarations', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('values', 'read'::authz.list_verb)));

CREATE POLICY procedure_value_corrections_scope_read ON procedure_value_corrections AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_value_corrections', 'read'::authz.list_verb)));

CREATE POLICY procedure_value_corrections_scope_insert ON procedure_value_corrections AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('procedure_value_corrections', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_value_corrections', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_values', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb)));

CREATE POLICY procedure_value_corrections_scope_update ON procedure_value_corrections AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_value_corrections', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_value_corrections', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('procedure_value_corrections', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_value_corrections', 'read'::authz.list_verb)));

CREATE POLICY procedure_values_scope_read ON procedure_values AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_values', 'read'::authz.list_verb)));

CREATE POLICY procedure_values_scope_insert ON procedure_values AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('procedure_values', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_values', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('app_installations', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedures', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('users', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('value_declarations', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('values', 'read'::authz.list_verb)));

CREATE POLICY procedure_values_scope_update ON procedure_values AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedure_values', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_values', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('procedure_values', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_values', 'read'::authz.list_verb)));

CREATE POLICY procedures_scope_read ON procedures AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedures', 'read'::authz.list_verb)));

CREATE POLICY procedures_scope_insert ON procedures AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('procedures', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedures', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('app_installations', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('asset_collection_elements', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_statuses', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_step_alternatives', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_templates', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('table_names', 'read'::authz.list_verb)));

CREATE POLICY procedures_scope_update ON procedures AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedures', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedures', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('procedures', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedures', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('app_installations', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_statuses', 'read'::authz.list_verb)));

CREATE POLICY quantity_kinds_scope_read ON quantity_kinds AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('quantity_kinds', 'read'::authz.list_verb)));

CREATE POLICY quantity_kinds_scope_insert ON quantity_kinds AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('quantity_kinds', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('quantity_kinds', 'read'::authz.list_verb)));

CREATE POLICY quantity_kinds_scope_update ON quantity_kinds AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('quantity_kinds', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('quantity_kinds', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('quantity_kinds', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('quantity_kinds', 'read'::authz.list_verb)));

CREATE POLICY range_enforcements_scope_read ON range_enforcements AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('range_enforcements', 'read'::authz.list_verb)));

CREATE POLICY range_enforcements_scope_insert ON range_enforcements AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('range_enforcements', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('range_enforcements', 'read'::authz.list_verb)));

CREATE POLICY range_enforcements_scope_update ON range_enforcements AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('range_enforcements', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('range_enforcements', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('range_enforcements', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('range_enforcements', 'read'::authz.list_verb)));

CREATE POLICY retrieval_procedure_templates_scope_read ON retrieval_procedure_templates AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('retrieval_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY retrieval_procedure_templates_scope_insert ON retrieval_procedure_templates AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('retrieval_procedure_templates', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('retrieval_procedure_templates', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('container_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('physical_asset_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_slots', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_templates', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb)));

CREATE POLICY retrieval_procedure_templates_scope_update ON retrieval_procedure_templates AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('retrieval_procedure_templates', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('retrieval_procedure_templates', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('retrieval_procedure_templates', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('retrieval_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY retrieval_procedures_scope_read ON retrieval_procedures AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('retrieval_procedures', 'read'::authz.list_verb)));

CREATE POLICY retrieval_procedures_scope_insert ON retrieval_procedures AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('retrieval_procedures', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('retrieval_procedures', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedures', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('retrieval_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY retrieval_procedures_scope_update ON retrieval_procedures AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('retrieval_procedures', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('retrieval_procedures', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('retrieval_procedures', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('retrieval_procedures', 'read'::authz.list_verb)));

CREATE POLICY sample_models_scope_read ON sample_models AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('sample_models', 'read'::authz.list_verb)));

CREATE POLICY sample_models_scope_insert ON sample_models AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('sample_models', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('sample_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('physical_asset_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('sample_source_models', 'read'::authz.list_verb)));

CREATE POLICY sample_models_scope_update ON sample_models AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('sample_models', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('sample_models', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('sample_models', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('sample_models', 'read'::authz.list_verb)));

CREATE POLICY sample_source_models_scope_read ON sample_source_models AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('sample_source_models', 'read'::authz.list_verb)));

CREATE POLICY sample_source_models_scope_insert ON sample_source_models AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('sample_source_models', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('sample_source_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('physical_asset_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb)));

CREATE POLICY sample_source_models_scope_update ON sample_source_models AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('sample_source_models', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('sample_source_models', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('sample_source_models', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('sample_source_models', 'read'::authz.list_verb)));

CREATE POLICY sample_sources_scope_read ON sample_sources AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('sample_sources', 'read'::authz.list_verb)));

CREATE POLICY sample_sources_scope_insert ON sample_sources AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('sample_sources', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('sample_sources', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('assets', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('physical_assets', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('sample_source_models', 'read'::authz.list_verb)));

CREATE POLICY sample_sources_scope_update ON sample_sources AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('sample_sources', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('sample_sources', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('sample_sources', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('sample_sources', 'read'::authz.list_verb)));

CREATE POLICY samples_scope_read ON samples AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('samples', 'read'::authz.list_verb)));

CREATE POLICY samples_scope_insert ON samples AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('samples', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('samples', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('assets', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('physical_assets', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('sample_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('sample_source_models', 'read'::authz.list_verb)));

CREATE POLICY samples_scope_update ON samples AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('samples', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('samples', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('samples', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('samples', 'read'::authz.list_verb)));

CREATE POLICY slot_role_pairs_scope_read ON slot_role_pairs AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('slot_role_pairs', 'read'::authz.list_verb)));

CREATE POLICY slot_role_pairs_scope_insert ON slot_role_pairs AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('slot_role_pairs', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('slot_role_pairs', 'read'::authz.list_verb)));

CREATE POLICY slot_role_pairs_scope_update ON slot_role_pairs AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('slot_role_pairs', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('slot_role_pairs', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('slot_role_pairs', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('slot_role_pairs', 'read'::authz.list_verb)));

CREATE POLICY slot_roles_scope_read ON slot_roles AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('slot_roles', 'read'::authz.list_verb)));

CREATE POLICY slot_roles_scope_insert ON slot_roles AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('slot_roles', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('slot_roles', 'read'::authz.list_verb)));

CREATE POLICY slot_roles_scope_update ON slot_roles AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('slot_roles', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('slot_roles', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('slot_roles', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('slot_roles', 'read'::authz.list_verb)));

CREATE POLICY statement_actions_scope_read ON statement_actions AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('statement_actions', 'read'::authz.list_verb)));

CREATE POLICY statement_actions_scope_insert ON statement_actions AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('statement_actions', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('statement_actions', 'read'::authz.list_verb)));

CREATE POLICY statement_actions_scope_update ON statement_actions AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('statement_actions', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('statement_actions', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('statement_actions', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('statement_actions', 'read'::authz.list_verb)));

CREATE POLICY step_cases_scope_read ON step_cases AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('step_cases', 'read'::authz.list_verb)));

CREATE POLICY step_cases_scope_insert ON step_cases AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('step_cases', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('step_cases', 'read'::authz.list_verb)));

CREATE POLICY step_cases_scope_update ON step_cases AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('step_cases', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('step_cases', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('step_cases', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('step_cases', 'read'::authz.list_verb)));

CREATE POLICY stop_kinds_scope_read ON stop_kinds AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('stop_kinds', 'read'::authz.list_verb)));

CREATE POLICY stop_kinds_scope_insert ON stop_kinds AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('stop_kinds', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('stop_kinds', 'read'::authz.list_verb)));

CREATE POLICY stop_kinds_scope_update ON stop_kinds AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('stop_kinds', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('stop_kinds', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('stop_kinds', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('stop_kinds', 'read'::authz.list_verb)));

CREATE POLICY storage_procedure_templates_scope_read ON storage_procedure_templates AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('storage_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY storage_procedure_templates_scope_insert ON storage_procedure_templates AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('storage_procedure_templates', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('storage_procedure_templates', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('container_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('physical_asset_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_slots', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_templates', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb)));

CREATE POLICY storage_procedure_templates_scope_update ON storage_procedure_templates AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('storage_procedure_templates', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('storage_procedure_templates', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('storage_procedure_templates', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('storage_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY storage_procedures_scope_read ON storage_procedures AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('storage_procedures', 'read'::authz.list_verb)));

CREATE POLICY storage_procedures_scope_insert ON storage_procedures AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('storage_procedures', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('storage_procedures', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedures', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('storage_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY storage_procedures_scope_update ON storage_procedures AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('storage_procedures', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('storage_procedures', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('storage_procedures', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('storage_procedures', 'read'::authz.list_verb)));

CREATE POLICY supernatant_procedure_templates_scope_read ON supernatant_procedure_templates AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('supernatant_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY supernatant_procedure_templates_scope_insert ON supernatant_procedure_templates AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('supernatant_procedure_templates', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('supernatant_procedure_templates', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_slots', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_templates', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('sample_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('volume_measuring_device_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('volumetric_container_models', 'read'::authz.list_verb)));

CREATE POLICY supernatant_procedure_templates_scope_update ON supernatant_procedure_templates AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('supernatant_procedure_templates', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('supernatant_procedure_templates', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('supernatant_procedure_templates', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('supernatant_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY supernatant_procedures_scope_read ON supernatant_procedures AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('supernatant_procedures', 'read'::authz.list_verb)));

CREATE POLICY supernatant_procedures_scope_insert ON supernatant_procedures AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('supernatant_procedures', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('supernatant_procedures', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedures', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('supernatant_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY supernatant_procedures_scope_update ON supernatant_procedures AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('supernatant_procedures', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('supernatant_procedures', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('supernatant_procedures', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('supernatant_procedures', 'read'::authz.list_verb)));

CREATE POLICY table_name_admitted_parents_scope_read ON table_name_admitted_parents AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('table_name_admitted_parents', 'read'::authz.list_verb)));

CREATE POLICY table_name_admitted_parents_scope_insert ON table_name_admitted_parents AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('table_name_admitted_parents', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('table_name_admitted_parents', 'read'::authz.list_verb)));

CREATE POLICY table_name_admitted_parents_scope_update ON table_name_admitted_parents AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('table_name_admitted_parents', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('table_name_admitted_parents', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('table_name_admitted_parents', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('table_name_admitted_parents', 'read'::authz.list_verb)));

CREATE POLICY table_name_ancestors_scope_read ON table_name_ancestors AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('table_name_ancestors', 'read'::authz.list_verb)));

CREATE POLICY table_name_ancestors_scope_insert ON table_name_ancestors AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('table_name_ancestors', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('table_name_ancestors', 'read'::authz.list_verb)));

CREATE POLICY table_name_ancestors_scope_update ON table_name_ancestors AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('table_name_ancestors', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('table_name_ancestors', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('table_name_ancestors', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('table_name_ancestors', 'read'::authz.list_verb)));

CREATE POLICY table_names_scope_read ON table_names AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('table_names', 'read'::authz.list_verb)));

CREATE POLICY table_names_scope_insert ON table_names AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('table_names', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('table_names', 'read'::authz.list_verb)));

CREATE POLICY table_names_scope_update ON table_names AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('table_names', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('table_names', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('table_names', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('table_names', 'read'::authz.list_verb)));

CREATE POLICY unit_rules_scope_read ON unit_rules AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('unit_rules', 'read'::authz.list_verb)));

CREATE POLICY unit_rules_scope_insert ON unit_rules AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('unit_rules', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('unit_rules', 'read'::authz.list_verb)));

CREATE POLICY unit_rules_scope_update ON unit_rules AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('unit_rules', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('unit_rules', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('unit_rules', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('unit_rules', 'read'::authz.list_verb)));

CREATE POLICY value_declarations_scope_read ON value_declarations AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('value_declarations', 'read'::authz.list_verb)));

CREATE POLICY value_declarations_scope_insert ON value_declarations AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('value_declarations', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('value_declarations', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('asset_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('catalog_functions', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('quantity_kinds', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('range_enforcements', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('slot_roles', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('table_names', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('value_kinds', 'read'::authz.list_verb)));

CREATE POLICY value_declarations_scope_update ON value_declarations AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('value_declarations', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('value_declarations', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('value_declarations', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('value_declarations', 'read'::authz.list_verb)));

CREATE POLICY value_declarations_scope_delete ON value_declarations AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('value_declarations', 'delete'::authz.list_verb))
    AND (SELECT authz.scope_allows('value_declarations', 'read'::authz.list_verb)));

CREATE POLICY value_deviations_scope_read ON value_deviations AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('value_deviations', 'read'::authz.list_verb)));

CREATE POLICY value_deviations_scope_insert ON value_deviations AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('value_deviations', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('value_deviations', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('values', 'read'::authz.list_verb)));

CREATE POLICY value_deviations_scope_update ON value_deviations AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('value_deviations', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('value_deviations', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('value_deviations', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('value_deviations', 'read'::authz.list_verb)));

CREATE POLICY value_kinds_scope_read ON value_kinds AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('value_kinds', 'read'::authz.list_verb)));

CREATE POLICY value_kinds_scope_insert ON value_kinds AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('value_kinds', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('value_kinds', 'read'::authz.list_verb)));

CREATE POLICY value_kinds_scope_update ON value_kinds AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('value_kinds', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('value_kinds', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('value_kinds', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('value_kinds', 'read'::authz.list_verb)));

CREATE POLICY values_scope_read ON values AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('values', 'read'::authz.list_verb)));

CREATE POLICY values_scope_insert ON values AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('values', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('values', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('asset_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('asset_property_values', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('assets', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('declaration_choices', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('model_property_values', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_argument_values', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_constraint_argument_values', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_origin_condition_values', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_values', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('table_names', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('value_declarations', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('value_kinds', 'read'::authz.list_verb)));

CREATE POLICY values_scope_update ON values AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('values', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('values', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('values', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('values', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('assets', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('declaration_choices', 'read'::authz.list_verb)));

CREATE POLICY values_scope_delete ON values AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('values', 'delete'::authz.list_verb))
    AND (SELECT authz.scope_allows('values', 'read'::authz.list_verb)));

CREATE POLICY variable_directions_scope_read ON variable_directions AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('variable_directions', 'read'::authz.list_verb)));

CREATE POLICY variable_directions_scope_insert ON variable_directions AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('variable_directions', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('variable_directions', 'read'::authz.list_verb)));

CREATE POLICY variable_directions_scope_update ON variable_directions AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('variable_directions', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('variable_directions', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('variable_directions', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('variable_directions', 'read'::authz.list_verb)));

CREATE POLICY volume_measuring_device_models_scope_read ON volume_measuring_device_models AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('volume_measuring_device_models', 'read'::authz.list_verb)));

CREATE POLICY volume_measuring_device_models_scope_insert ON volume_measuring_device_models AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('volume_measuring_device_models', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('volume_measuring_device_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('physical_asset_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb)));

CREATE POLICY volume_measuring_device_models_scope_update ON volume_measuring_device_models AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('volume_measuring_device_models', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('volume_measuring_device_models', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('volume_measuring_device_models', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('volume_measuring_device_models', 'read'::authz.list_verb)));

CREATE POLICY volume_measuring_devices_scope_read ON volume_measuring_devices AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('volume_measuring_devices', 'read'::authz.list_verb)));

CREATE POLICY volume_measuring_devices_scope_insert ON volume_measuring_devices AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('volume_measuring_devices', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('volume_measuring_devices', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('assets', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('physical_assets', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('volume_measuring_device_models', 'read'::authz.list_verb)));

CREATE POLICY volume_measuring_devices_scope_update ON volume_measuring_devices AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('volume_measuring_devices', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('volume_measuring_devices', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('volume_measuring_devices', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('volume_measuring_devices', 'read'::authz.list_verb)));

CREATE POLICY volumetric_container_models_scope_read ON volumetric_container_models AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('volumetric_container_models', 'read'::authz.list_verb)));

CREATE POLICY volumetric_container_models_scope_insert ON volumetric_container_models AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('volumetric_container_models', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('volumetric_container_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('container_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb)));

CREATE POLICY volumetric_container_models_scope_update ON volumetric_container_models AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('volumetric_container_models', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('volumetric_container_models', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('volumetric_container_models', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('volumetric_container_models', 'read'::authz.list_verb)));

CREATE POLICY volumetric_containers_scope_read ON volumetric_containers AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('volumetric_containers', 'read'::authz.list_verb)));

CREATE POLICY volumetric_containers_scope_insert ON volumetric_containers AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('volumetric_containers', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('volumetric_containers', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('assets', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('containers', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('volumetric_container_models', 'read'::authz.list_verb)));

CREATE POLICY volumetric_containers_scope_update ON volumetric_containers AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('volumetric_containers', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('volumetric_containers', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('volumetric_containers', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('volumetric_containers', 'read'::authz.list_verb)));

CREATE POLICY weighed_container_models_scope_read ON weighed_container_models AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('weighed_container_models', 'read'::authz.list_verb)));

CREATE POLICY weighed_container_models_scope_insert ON weighed_container_models AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('weighed_container_models', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('weighed_container_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('container_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb)));

CREATE POLICY weighed_container_models_scope_update ON weighed_container_models AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('weighed_container_models', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('weighed_container_models', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('weighed_container_models', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('weighed_container_models', 'read'::authz.list_verb)));

CREATE POLICY weighed_volumetric_container_models_scope_read ON weighed_volumetric_container_models AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('weighed_volumetric_container_models', 'read'::authz.list_verb)));

CREATE POLICY weighed_volumetric_container_models_scope_insert ON weighed_volumetric_container_models AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('weighed_volumetric_container_models', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('weighed_volumetric_container_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('volumetric_container_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('weighed_container_models', 'read'::authz.list_verb)));

CREATE POLICY weighed_volumetric_container_models_scope_update ON weighed_volumetric_container_models AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('weighed_volumetric_container_models', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('weighed_volumetric_container_models', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('weighed_volumetric_container_models', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('weighed_volumetric_container_models', 'read'::authz.list_verb)));

CREATE POLICY weighing_device_models_scope_read ON weighing_device_models AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('weighing_device_models', 'read'::authz.list_verb)));

CREATE POLICY weighing_device_models_scope_insert ON weighing_device_models AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('weighing_device_models', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('weighing_device_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('physical_asset_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb)));

CREATE POLICY weighing_device_models_scope_update ON weighing_device_models AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('weighing_device_models', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('weighing_device_models', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('weighing_device_models', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('weighing_device_models', 'read'::authz.list_verb)));

CREATE POLICY weighing_devices_scope_read ON weighing_devices AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('weighing_devices', 'read'::authz.list_verb)));

CREATE POLICY weighing_devices_scope_insert ON weighing_devices AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('weighing_devices', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('weighing_devices', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('assets', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('physical_assets', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('weighing_device_models', 'read'::authz.list_verb)));

CREATE POLICY weighing_devices_scope_update ON weighing_devices AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('weighing_devices', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('weighing_devices', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('weighing_devices', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('weighing_devices', 'read'::authz.list_verb)));

CREATE POLICY weighing_procedure_templates_scope_read ON weighing_procedure_templates AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('weighing_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY weighing_procedure_templates_scope_insert ON weighing_procedure_templates AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('weighing_procedure_templates', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('weighing_procedure_templates', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('physical_asset_models', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_template_slots', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedure_templates', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('weighing_device_models', 'read'::authz.list_verb)));

CREATE POLICY weighing_procedure_templates_scope_update ON weighing_procedure_templates AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('weighing_procedure_templates', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('weighing_procedure_templates', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('weighing_procedure_templates', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('weighing_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY weighing_procedures_scope_read ON weighing_procedures AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('weighing_procedures', 'read'::authz.list_verb)));

CREATE POLICY weighing_procedures_scope_insert ON weighing_procedures AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('weighing_procedures', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('weighing_procedures', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedures', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('resources', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('weighing_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY weighing_procedures_scope_update ON weighing_procedures AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('weighing_procedures', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('weighing_procedures', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('weighing_procedures', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('weighing_procedures', 'read'::authz.list_verb)));
