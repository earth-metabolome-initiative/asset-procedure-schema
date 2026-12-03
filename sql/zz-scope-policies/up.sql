CREATE POLICY aliquoting_procedure_templates_bot_block ON aliquoting_procedure_templates AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY aliquoting_procedure_templates_delegated_consent ON aliquoting_procedure_templates AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY aliquoting_procedure_templates_bot_read ON aliquoting_procedure_templates AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('aliquoting_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY aliquoting_procedure_templates_bot_insert ON aliquoting_procedure_templates AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('aliquoting_procedure_templates', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('aliquoting_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY aliquoting_procedure_templates_bot_update ON aliquoting_procedure_templates AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('aliquoting_procedure_templates', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('aliquoting_procedure_templates', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('aliquoting_procedure_templates', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('aliquoting_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY aliquoting_procedure_templates_bot_delete ON aliquoting_procedure_templates AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('aliquoting_procedure_templates', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('aliquoting_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY aliquoting_procedures_bot_block ON aliquoting_procedures AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY aliquoting_procedures_delegated_consent ON aliquoting_procedures AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY aliquoting_procedures_bot_read ON aliquoting_procedures AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('aliquoting_procedures', 'read'::authz.list_verb)));

CREATE POLICY aliquoting_procedures_bot_insert ON aliquoting_procedures AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('aliquoting_procedures', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('aliquoting_procedures', 'read'::authz.list_verb)));

CREATE POLICY aliquoting_procedures_bot_update ON aliquoting_procedures AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('aliquoting_procedures', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('aliquoting_procedures', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('aliquoting_procedures', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('aliquoting_procedures', 'read'::authz.list_verb)));

CREATE POLICY aliquoting_procedures_bot_delete ON aliquoting_procedures AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('aliquoting_procedures', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('aliquoting_procedures', 'read'::authz.list_verb)));

CREATE POLICY asset_lifecycle_facts_bot_block ON asset_lifecycle_facts AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY asset_lifecycle_facts_delegated_consent ON asset_lifecycle_facts AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY asset_lifecycle_facts_bot_read ON asset_lifecycle_facts AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('asset_lifecycle_facts', 'read'::authz.list_verb)));

CREATE POLICY asset_lifecycle_facts_bot_insert ON asset_lifecycle_facts AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('asset_lifecycle_facts', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('asset_lifecycle_facts', 'read'::authz.list_verb)));

CREATE POLICY asset_lifecycle_facts_bot_update ON asset_lifecycle_facts AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('asset_lifecycle_facts', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('asset_lifecycle_facts', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('asset_lifecycle_facts', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('asset_lifecycle_facts', 'read'::authz.list_verb)));

CREATE POLICY asset_lifecycle_facts_bot_delete ON asset_lifecycle_facts AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('asset_lifecycle_facts', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('asset_lifecycle_facts', 'read'::authz.list_verb)));

CREATE POLICY asset_model_ancestors_bot_block ON asset_model_ancestors AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY asset_model_ancestors_delegated_consent ON asset_model_ancestors AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY asset_model_ancestors_bot_read ON asset_model_ancestors AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('asset_model_ancestors', 'read'::authz.list_verb)));

CREATE POLICY asset_model_ancestors_bot_insert ON asset_model_ancestors AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('asset_model_ancestors', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('asset_model_ancestors', 'read'::authz.list_verb)));

CREATE POLICY asset_model_ancestors_bot_update ON asset_model_ancestors AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('asset_model_ancestors', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('asset_model_ancestors', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('asset_model_ancestors', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('asset_model_ancestors', 'read'::authz.list_verb)));

CREATE POLICY asset_model_ancestors_bot_delete ON asset_model_ancestors AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('asset_model_ancestors', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('asset_model_ancestors', 'read'::authz.list_verb)));

CREATE POLICY asset_models_bot_block ON asset_models AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY asset_models_delegated_consent ON asset_models AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY asset_models_bot_read ON asset_models AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('asset_models', 'read'::authz.list_verb)));

CREATE POLICY asset_models_bot_insert ON asset_models AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('asset_models', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('asset_models', 'read'::authz.list_verb)));

CREATE POLICY asset_models_bot_update ON asset_models AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('asset_models', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('asset_models', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('asset_models', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('asset_models', 'read'::authz.list_verb)));

CREATE POLICY asset_models_bot_delete ON asset_models AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('asset_models', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('asset_models', 'read'::authz.list_verb)));

CREATE POLICY asset_move_kinds_bot_block ON asset_move_kinds AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY asset_move_kinds_delegated_consent ON asset_move_kinds AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY asset_move_kinds_bot_read ON asset_move_kinds AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('asset_move_kinds', 'read'::authz.list_verb)));

CREATE POLICY asset_move_kinds_bot_insert ON asset_move_kinds AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('asset_move_kinds', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('asset_move_kinds', 'read'::authz.list_verb)));

CREATE POLICY asset_move_kinds_bot_update ON asset_move_kinds AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('asset_move_kinds', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('asset_move_kinds', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('asset_move_kinds', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('asset_move_kinds', 'read'::authz.list_verb)));

CREATE POLICY asset_move_kinds_bot_delete ON asset_move_kinds AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('asset_move_kinds', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('asset_move_kinds', 'read'::authz.list_verb)));

CREATE POLICY asset_moves_bot_block ON asset_moves AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY asset_moves_delegated_consent ON asset_moves AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY asset_moves_bot_read ON asset_moves AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('asset_moves', 'read'::authz.list_verb)));

CREATE POLICY asset_moves_bot_insert ON asset_moves AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('asset_moves', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('asset_moves', 'read'::authz.list_verb)));

CREATE POLICY asset_moves_bot_update ON asset_moves AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('asset_moves', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('asset_moves', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('asset_moves', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('asset_moves', 'read'::authz.list_verb)));

CREATE POLICY asset_moves_bot_delete ON asset_moves AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('asset_moves', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('asset_moves', 'read'::authz.list_verb)));

CREATE POLICY asset_uses_bot_block ON asset_uses AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY asset_uses_delegated_consent ON asset_uses AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY asset_uses_bot_read ON asset_uses AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('asset_uses', 'read'::authz.list_verb)));

CREATE POLICY asset_uses_bot_insert ON asset_uses AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('asset_uses', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('asset_uses', 'read'::authz.list_verb)));

CREATE POLICY asset_uses_bot_update ON asset_uses AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('asset_uses', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('asset_uses', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('asset_uses', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('asset_uses', 'read'::authz.list_verb)));

CREATE POLICY asset_uses_bot_delete ON asset_uses AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('asset_uses', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('asset_uses', 'read'::authz.list_verb)));

CREATE POLICY assets_bot_block ON assets AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY assets_delegated_consent ON assets AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY assets_bot_read ON assets AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('assets', 'read'::authz.list_verb)));

CREATE POLICY assets_bot_insert ON assets AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('assets', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('assets', 'read'::authz.list_verb)));

CREATE POLICY assets_bot_update ON assets AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('assets', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('assets', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('assets', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('assets', 'read'::authz.list_verb)));

CREATE POLICY assets_bot_delete ON assets AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('assets', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('assets', 'read'::authz.list_verb)));

CREATE POLICY ball_mill_machine_models_bot_block ON ball_mill_machine_models AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY ball_mill_machine_models_delegated_consent ON ball_mill_machine_models AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY ball_mill_machine_models_bot_read ON ball_mill_machine_models AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('ball_mill_machine_models', 'read'::authz.list_verb)));

CREATE POLICY ball_mill_machine_models_bot_insert ON ball_mill_machine_models AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('ball_mill_machine_models', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('ball_mill_machine_models', 'read'::authz.list_verb)));

CREATE POLICY ball_mill_machine_models_bot_update ON ball_mill_machine_models AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('ball_mill_machine_models', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('ball_mill_machine_models', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('ball_mill_machine_models', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('ball_mill_machine_models', 'read'::authz.list_verb)));

CREATE POLICY ball_mill_machine_models_bot_delete ON ball_mill_machine_models AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('ball_mill_machine_models', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('ball_mill_machine_models', 'read'::authz.list_verb)));

CREATE POLICY ball_mill_machines_bot_block ON ball_mill_machines AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY ball_mill_machines_delegated_consent ON ball_mill_machines AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY ball_mill_machines_bot_read ON ball_mill_machines AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('ball_mill_machines', 'read'::authz.list_verb)));

CREATE POLICY ball_mill_machines_bot_insert ON ball_mill_machines AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('ball_mill_machines', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('ball_mill_machines', 'read'::authz.list_verb)));

CREATE POLICY ball_mill_machines_bot_update ON ball_mill_machines AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('ball_mill_machines', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('ball_mill_machines', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('ball_mill_machines', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('ball_mill_machines', 'read'::authz.list_verb)));

CREATE POLICY ball_mill_machines_bot_delete ON ball_mill_machines AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('ball_mill_machines', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('ball_mill_machines', 'read'::authz.list_verb)));

CREATE POLICY ball_mill_procedure_templates_bot_block ON ball_mill_procedure_templates AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY ball_mill_procedure_templates_delegated_consent ON ball_mill_procedure_templates AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY ball_mill_procedure_templates_bot_read ON ball_mill_procedure_templates AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('ball_mill_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY ball_mill_procedure_templates_bot_insert ON ball_mill_procedure_templates AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('ball_mill_procedure_templates', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('ball_mill_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY ball_mill_procedure_templates_bot_update ON ball_mill_procedure_templates AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('ball_mill_procedure_templates', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('ball_mill_procedure_templates', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('ball_mill_procedure_templates', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('ball_mill_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY ball_mill_procedure_templates_bot_delete ON ball_mill_procedure_templates AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('ball_mill_procedure_templates', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('ball_mill_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY ball_mill_procedures_bot_block ON ball_mill_procedures AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY ball_mill_procedures_delegated_consent ON ball_mill_procedures AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY ball_mill_procedures_bot_read ON ball_mill_procedures AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('ball_mill_procedures', 'read'::authz.list_verb)));

CREATE POLICY ball_mill_procedures_bot_insert ON ball_mill_procedures AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('ball_mill_procedures', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('ball_mill_procedures', 'read'::authz.list_verb)));

CREATE POLICY ball_mill_procedures_bot_update ON ball_mill_procedures AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('ball_mill_procedures', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('ball_mill_procedures', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('ball_mill_procedures', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('ball_mill_procedures', 'read'::authz.list_verb)));

CREATE POLICY ball_mill_procedures_bot_delete ON ball_mill_procedures AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('ball_mill_procedures', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('ball_mill_procedures', 'read'::authz.list_verb)));

CREATE POLICY bead_models_bot_block ON bead_models AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY bead_models_delegated_consent ON bead_models AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY bead_models_bot_read ON bead_models AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('bead_models', 'read'::authz.list_verb)));

CREATE POLICY bead_models_bot_insert ON bead_models AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('bead_models', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('bead_models', 'read'::authz.list_verb)));

CREATE POLICY bead_models_bot_update ON bead_models AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('bead_models', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('bead_models', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('bead_models', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('bead_models', 'read'::authz.list_verb)));

CREATE POLICY bead_models_bot_delete ON bead_models AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('bead_models', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('bead_models', 'read'::authz.list_verb)));

CREATE POLICY brands_bot_block ON brands AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY brands_delegated_consent ON brands AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY brands_bot_read ON brands AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('brands', 'read'::authz.list_verb)));

CREATE POLICY brands_bot_insert ON brands AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('brands', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('brands', 'read'::authz.list_verb)));

CREATE POLICY brands_bot_update ON brands AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('brands', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('brands', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('brands', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('brands', 'read'::authz.list_verb)));

CREATE POLICY brands_bot_delete ON brands AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('brands', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('brands', 'read'::authz.list_verb)));

CREATE POLICY camera_models_bot_block ON camera_models AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY camera_models_delegated_consent ON camera_models AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY camera_models_bot_read ON camera_models AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('camera_models', 'read'::authz.list_verb)));

CREATE POLICY camera_models_bot_insert ON camera_models AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('camera_models', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('camera_models', 'read'::authz.list_verb)));

CREATE POLICY camera_models_bot_update ON camera_models AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('camera_models', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('camera_models', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('camera_models', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('camera_models', 'read'::authz.list_verb)));

CREATE POLICY camera_models_bot_delete ON camera_models AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('camera_models', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('camera_models', 'read'::authz.list_verb)));

CREATE POLICY cameras_bot_block ON cameras AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY cameras_delegated_consent ON cameras AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY cameras_bot_read ON cameras AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('cameras', 'read'::authz.list_verb)));

CREATE POLICY cameras_bot_insert ON cameras AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('cameras', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('cameras', 'read'::authz.list_verb)));

CREATE POLICY cameras_bot_update ON cameras AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('cameras', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('cameras', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('cameras', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('cameras', 'read'::authz.list_verb)));

CREATE POLICY cameras_bot_delete ON cameras AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('cameras', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('cameras', 'read'::authz.list_verb)));

CREATE POLICY centrifuge_models_bot_block ON centrifuge_models AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY centrifuge_models_delegated_consent ON centrifuge_models AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY centrifuge_models_bot_read ON centrifuge_models AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('centrifuge_models', 'read'::authz.list_verb)));

CREATE POLICY centrifuge_models_bot_insert ON centrifuge_models AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('centrifuge_models', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('centrifuge_models', 'read'::authz.list_verb)));

CREATE POLICY centrifuge_models_bot_update ON centrifuge_models AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('centrifuge_models', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('centrifuge_models', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('centrifuge_models', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('centrifuge_models', 'read'::authz.list_verb)));

CREATE POLICY centrifuge_models_bot_delete ON centrifuge_models AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('centrifuge_models', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('centrifuge_models', 'read'::authz.list_verb)));

CREATE POLICY centrifuge_procedure_templates_bot_block ON centrifuge_procedure_templates AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY centrifuge_procedure_templates_delegated_consent ON centrifuge_procedure_templates AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY centrifuge_procedure_templates_bot_read ON centrifuge_procedure_templates AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('centrifuge_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY centrifuge_procedure_templates_bot_insert ON centrifuge_procedure_templates AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('centrifuge_procedure_templates', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('centrifuge_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY centrifuge_procedure_templates_bot_update ON centrifuge_procedure_templates AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('centrifuge_procedure_templates', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('centrifuge_procedure_templates', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('centrifuge_procedure_templates', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('centrifuge_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY centrifuge_procedure_templates_bot_delete ON centrifuge_procedure_templates AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('centrifuge_procedure_templates', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('centrifuge_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY centrifuge_procedures_bot_block ON centrifuge_procedures AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY centrifuge_procedures_delegated_consent ON centrifuge_procedures AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY centrifuge_procedures_bot_read ON centrifuge_procedures AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('centrifuge_procedures', 'read'::authz.list_verb)));

CREATE POLICY centrifuge_procedures_bot_insert ON centrifuge_procedures AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('centrifuge_procedures', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('centrifuge_procedures', 'read'::authz.list_verb)));

CREATE POLICY centrifuge_procedures_bot_update ON centrifuge_procedures AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('centrifuge_procedures', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('centrifuge_procedures', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('centrifuge_procedures', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('centrifuge_procedures', 'read'::authz.list_verb)));

CREATE POLICY centrifuge_procedures_bot_delete ON centrifuge_procedures AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('centrifuge_procedures', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('centrifuge_procedures', 'read'::authz.list_verb)));

CREATE POLICY centrifuges_bot_block ON centrifuges AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY centrifuges_delegated_consent ON centrifuges AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY centrifuges_bot_read ON centrifuges AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('centrifuges', 'read'::authz.list_verb)));

CREATE POLICY centrifuges_bot_insert ON centrifuges AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('centrifuges', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('centrifuges', 'read'::authz.list_verb)));

CREATE POLICY centrifuges_bot_update ON centrifuges AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('centrifuges', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('centrifuges', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('centrifuges', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('centrifuges', 'read'::authz.list_verb)));

CREATE POLICY centrifuges_bot_delete ON centrifuges AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('centrifuges', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('centrifuges', 'read'::authz.list_verb)));

CREATE POLICY commercial_ball_mill_machine_lots_bot_block ON commercial_ball_mill_machine_lots AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY commercial_ball_mill_machine_lots_delegated_consent ON commercial_ball_mill_machine_lots AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY commercial_ball_mill_machine_lots_bot_read ON commercial_ball_mill_machine_lots AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('commercial_ball_mill_machine_lots', 'read'::authz.list_verb)));

CREATE POLICY commercial_ball_mill_machine_lots_bot_insert ON commercial_ball_mill_machine_lots AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('commercial_ball_mill_machine_lots', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_ball_mill_machine_lots', 'read'::authz.list_verb)));

CREATE POLICY commercial_ball_mill_machine_lots_bot_update ON commercial_ball_mill_machine_lots AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('commercial_ball_mill_machine_lots', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_ball_mill_machine_lots', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('commercial_ball_mill_machine_lots', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_ball_mill_machine_lots', 'read'::authz.list_verb)));

CREATE POLICY commercial_ball_mill_machine_lots_bot_delete ON commercial_ball_mill_machine_lots AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('commercial_ball_mill_machine_lots', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_ball_mill_machine_lots', 'read'::authz.list_verb)));

CREATE POLICY commercial_ball_mill_machine_models_bot_block ON commercial_ball_mill_machine_models AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY commercial_ball_mill_machine_models_delegated_consent ON commercial_ball_mill_machine_models AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY commercial_ball_mill_machine_models_bot_read ON commercial_ball_mill_machine_models AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('commercial_ball_mill_machine_models', 'read'::authz.list_verb)));

CREATE POLICY commercial_ball_mill_machine_models_bot_insert ON commercial_ball_mill_machine_models AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('commercial_ball_mill_machine_models', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_ball_mill_machine_models', 'read'::authz.list_verb)));

CREATE POLICY commercial_ball_mill_machine_models_bot_update ON commercial_ball_mill_machine_models AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('commercial_ball_mill_machine_models', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_ball_mill_machine_models', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('commercial_ball_mill_machine_models', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_ball_mill_machine_models', 'read'::authz.list_verb)));

CREATE POLICY commercial_ball_mill_machine_models_bot_delete ON commercial_ball_mill_machine_models AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('commercial_ball_mill_machine_models', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_ball_mill_machine_models', 'read'::authz.list_verb)));

CREATE POLICY commercial_camera_lots_bot_block ON commercial_camera_lots AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY commercial_camera_lots_delegated_consent ON commercial_camera_lots AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY commercial_camera_lots_bot_read ON commercial_camera_lots AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('commercial_camera_lots', 'read'::authz.list_verb)));

CREATE POLICY commercial_camera_lots_bot_insert ON commercial_camera_lots AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('commercial_camera_lots', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_camera_lots', 'read'::authz.list_verb)));

CREATE POLICY commercial_camera_lots_bot_update ON commercial_camera_lots AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('commercial_camera_lots', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_camera_lots', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('commercial_camera_lots', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_camera_lots', 'read'::authz.list_verb)));

CREATE POLICY commercial_camera_lots_bot_delete ON commercial_camera_lots AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('commercial_camera_lots', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_camera_lots', 'read'::authz.list_verb)));

CREATE POLICY commercial_camera_models_bot_block ON commercial_camera_models AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY commercial_camera_models_delegated_consent ON commercial_camera_models AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY commercial_camera_models_bot_read ON commercial_camera_models AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('commercial_camera_models', 'read'::authz.list_verb)));

CREATE POLICY commercial_camera_models_bot_insert ON commercial_camera_models AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('commercial_camera_models', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_camera_models', 'read'::authz.list_verb)));

CREATE POLICY commercial_camera_models_bot_update ON commercial_camera_models AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('commercial_camera_models', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_camera_models', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('commercial_camera_models', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_camera_models', 'read'::authz.list_verb)));

CREATE POLICY commercial_camera_models_bot_delete ON commercial_camera_models AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('commercial_camera_models', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_camera_models', 'read'::authz.list_verb)));

CREATE POLICY commercial_centrifuge_lots_bot_block ON commercial_centrifuge_lots AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY commercial_centrifuge_lots_delegated_consent ON commercial_centrifuge_lots AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY commercial_centrifuge_lots_bot_read ON commercial_centrifuge_lots AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('commercial_centrifuge_lots', 'read'::authz.list_verb)));

CREATE POLICY commercial_centrifuge_lots_bot_insert ON commercial_centrifuge_lots AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('commercial_centrifuge_lots', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_centrifuge_lots', 'read'::authz.list_verb)));

CREATE POLICY commercial_centrifuge_lots_bot_update ON commercial_centrifuge_lots AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('commercial_centrifuge_lots', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_centrifuge_lots', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('commercial_centrifuge_lots', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_centrifuge_lots', 'read'::authz.list_verb)));

CREATE POLICY commercial_centrifuge_lots_bot_delete ON commercial_centrifuge_lots AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('commercial_centrifuge_lots', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_centrifuge_lots', 'read'::authz.list_verb)));

CREATE POLICY commercial_centrifuge_models_bot_block ON commercial_centrifuge_models AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY commercial_centrifuge_models_delegated_consent ON commercial_centrifuge_models AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY commercial_centrifuge_models_bot_read ON commercial_centrifuge_models AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('commercial_centrifuge_models', 'read'::authz.list_verb)));

CREATE POLICY commercial_centrifuge_models_bot_insert ON commercial_centrifuge_models AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('commercial_centrifuge_models', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_centrifuge_models', 'read'::authz.list_verb)));

CREATE POLICY commercial_centrifuge_models_bot_update ON commercial_centrifuge_models AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('commercial_centrifuge_models', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_centrifuge_models', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('commercial_centrifuge_models', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_centrifuge_models', 'read'::authz.list_verb)));

CREATE POLICY commercial_centrifuge_models_bot_delete ON commercial_centrifuge_models AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('commercial_centrifuge_models', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_centrifuge_models', 'read'::authz.list_verb)));

CREATE POLICY commercial_freeze_dryer_lots_bot_block ON commercial_freeze_dryer_lots AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY commercial_freeze_dryer_lots_delegated_consent ON commercial_freeze_dryer_lots AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY commercial_freeze_dryer_lots_bot_read ON commercial_freeze_dryer_lots AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('commercial_freeze_dryer_lots', 'read'::authz.list_verb)));

CREATE POLICY commercial_freeze_dryer_lots_bot_insert ON commercial_freeze_dryer_lots AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('commercial_freeze_dryer_lots', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_freeze_dryer_lots', 'read'::authz.list_verb)));

CREATE POLICY commercial_freeze_dryer_lots_bot_update ON commercial_freeze_dryer_lots AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('commercial_freeze_dryer_lots', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_freeze_dryer_lots', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('commercial_freeze_dryer_lots', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_freeze_dryer_lots', 'read'::authz.list_verb)));

CREATE POLICY commercial_freeze_dryer_lots_bot_delete ON commercial_freeze_dryer_lots AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('commercial_freeze_dryer_lots', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_freeze_dryer_lots', 'read'::authz.list_verb)));

CREATE POLICY commercial_freeze_dryer_models_bot_block ON commercial_freeze_dryer_models AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY commercial_freeze_dryer_models_delegated_consent ON commercial_freeze_dryer_models AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY commercial_freeze_dryer_models_bot_read ON commercial_freeze_dryer_models AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('commercial_freeze_dryer_models', 'read'::authz.list_verb)));

CREATE POLICY commercial_freeze_dryer_models_bot_insert ON commercial_freeze_dryer_models AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('commercial_freeze_dryer_models', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_freeze_dryer_models', 'read'::authz.list_verb)));

CREATE POLICY commercial_freeze_dryer_models_bot_update ON commercial_freeze_dryer_models AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('commercial_freeze_dryer_models', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_freeze_dryer_models', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('commercial_freeze_dryer_models', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_freeze_dryer_models', 'read'::authz.list_verb)));

CREATE POLICY commercial_freeze_dryer_models_bot_delete ON commercial_freeze_dryer_models AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('commercial_freeze_dryer_models', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_freeze_dryer_models', 'read'::authz.list_verb)));

CREATE POLICY commercial_freezer_lots_bot_block ON commercial_freezer_lots AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY commercial_freezer_lots_delegated_consent ON commercial_freezer_lots AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY commercial_freezer_lots_bot_read ON commercial_freezer_lots AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('commercial_freezer_lots', 'read'::authz.list_verb)));

CREATE POLICY commercial_freezer_lots_bot_insert ON commercial_freezer_lots AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('commercial_freezer_lots', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_freezer_lots', 'read'::authz.list_verb)));

CREATE POLICY commercial_freezer_lots_bot_update ON commercial_freezer_lots AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('commercial_freezer_lots', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_freezer_lots', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('commercial_freezer_lots', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_freezer_lots', 'read'::authz.list_verb)));

CREATE POLICY commercial_freezer_lots_bot_delete ON commercial_freezer_lots AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('commercial_freezer_lots', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_freezer_lots', 'read'::authz.list_verb)));

CREATE POLICY commercial_freezer_models_bot_block ON commercial_freezer_models AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY commercial_freezer_models_delegated_consent ON commercial_freezer_models AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY commercial_freezer_models_bot_read ON commercial_freezer_models AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('commercial_freezer_models', 'read'::authz.list_verb)));

CREATE POLICY commercial_freezer_models_bot_insert ON commercial_freezer_models AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('commercial_freezer_models', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_freezer_models', 'read'::authz.list_verb)));

CREATE POLICY commercial_freezer_models_bot_update ON commercial_freezer_models AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('commercial_freezer_models', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_freezer_models', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('commercial_freezer_models', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_freezer_models', 'read'::authz.list_verb)));

CREATE POLICY commercial_freezer_models_bot_delete ON commercial_freezer_models AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('commercial_freezer_models', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_freezer_models', 'read'::authz.list_verb)));

CREATE POLICY commercial_geopositioning_device_lots_bot_block ON commercial_geopositioning_device_lots AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY commercial_geopositioning_device_lots_delegated_consent ON commercial_geopositioning_device_lots AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY commercial_geopositioning_device_lots_bot_read ON commercial_geopositioning_device_lots AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('commercial_geopositioning_device_lots', 'read'::authz.list_verb)));

CREATE POLICY commercial_geopositioning_device_lots_bot_insert ON commercial_geopositioning_device_lots AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('commercial_geopositioning_device_lots', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_geopositioning_device_lots', 'read'::authz.list_verb)));

CREATE POLICY commercial_geopositioning_device_lots_bot_update ON commercial_geopositioning_device_lots AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('commercial_geopositioning_device_lots', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_geopositioning_device_lots', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('commercial_geopositioning_device_lots', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_geopositioning_device_lots', 'read'::authz.list_verb)));

CREATE POLICY commercial_geopositioning_device_lots_bot_delete ON commercial_geopositioning_device_lots AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('commercial_geopositioning_device_lots', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_geopositioning_device_lots', 'read'::authz.list_verb)));

CREATE POLICY commercial_geopositioning_device_models_bot_block ON commercial_geopositioning_device_models AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY commercial_geopositioning_device_models_delegated_consent ON commercial_geopositioning_device_models AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY commercial_geopositioning_device_models_bot_read ON commercial_geopositioning_device_models AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('commercial_geopositioning_device_models', 'read'::authz.list_verb)));

CREATE POLICY commercial_geopositioning_device_models_bot_insert ON commercial_geopositioning_device_models AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('commercial_geopositioning_device_models', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_geopositioning_device_models', 'read'::authz.list_verb)));

CREATE POLICY commercial_geopositioning_device_models_bot_update ON commercial_geopositioning_device_models AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('commercial_geopositioning_device_models', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_geopositioning_device_models', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('commercial_geopositioning_device_models', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_geopositioning_device_models', 'read'::authz.list_verb)));

CREATE POLICY commercial_geopositioning_device_models_bot_delete ON commercial_geopositioning_device_models AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('commercial_geopositioning_device_models', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_geopositioning_device_models', 'read'::authz.list_verb)));

CREATE POLICY commercial_marker_lots_bot_block ON commercial_marker_lots AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY commercial_marker_lots_delegated_consent ON commercial_marker_lots AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY commercial_marker_lots_bot_read ON commercial_marker_lots AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('commercial_marker_lots', 'read'::authz.list_verb)));

CREATE POLICY commercial_marker_lots_bot_insert ON commercial_marker_lots AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('commercial_marker_lots', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_marker_lots', 'read'::authz.list_verb)));

CREATE POLICY commercial_marker_lots_bot_update ON commercial_marker_lots AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('commercial_marker_lots', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_marker_lots', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('commercial_marker_lots', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_marker_lots', 'read'::authz.list_verb)));

CREATE POLICY commercial_marker_lots_bot_delete ON commercial_marker_lots AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('commercial_marker_lots', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_marker_lots', 'read'::authz.list_verb)));

CREATE POLICY commercial_marker_models_bot_block ON commercial_marker_models AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY commercial_marker_models_delegated_consent ON commercial_marker_models AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY commercial_marker_models_bot_read ON commercial_marker_models AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('commercial_marker_models', 'read'::authz.list_verb)));

CREATE POLICY commercial_marker_models_bot_insert ON commercial_marker_models AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('commercial_marker_models', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_marker_models', 'read'::authz.list_verb)));

CREATE POLICY commercial_marker_models_bot_update ON commercial_marker_models AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('commercial_marker_models', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_marker_models', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('commercial_marker_models', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_marker_models', 'read'::authz.list_verb)));

CREATE POLICY commercial_marker_models_bot_delete ON commercial_marker_models AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('commercial_marker_models', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_marker_models', 'read'::authz.list_verb)));

CREATE POLICY commercial_mass_spectrometer_lots_bot_block ON commercial_mass_spectrometer_lots AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY commercial_mass_spectrometer_lots_delegated_consent ON commercial_mass_spectrometer_lots AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY commercial_mass_spectrometer_lots_bot_read ON commercial_mass_spectrometer_lots AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('commercial_mass_spectrometer_lots', 'read'::authz.list_verb)));

CREATE POLICY commercial_mass_spectrometer_lots_bot_insert ON commercial_mass_spectrometer_lots AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('commercial_mass_spectrometer_lots', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_mass_spectrometer_lots', 'read'::authz.list_verb)));

CREATE POLICY commercial_mass_spectrometer_lots_bot_update ON commercial_mass_spectrometer_lots AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('commercial_mass_spectrometer_lots', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_mass_spectrometer_lots', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('commercial_mass_spectrometer_lots', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_mass_spectrometer_lots', 'read'::authz.list_verb)));

CREATE POLICY commercial_mass_spectrometer_lots_bot_delete ON commercial_mass_spectrometer_lots AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('commercial_mass_spectrometer_lots', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_mass_spectrometer_lots', 'read'::authz.list_verb)));

CREATE POLICY commercial_mass_spectrometer_models_bot_block ON commercial_mass_spectrometer_models AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY commercial_mass_spectrometer_models_delegated_consent ON commercial_mass_spectrometer_models AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY commercial_mass_spectrometer_models_bot_read ON commercial_mass_spectrometer_models AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('commercial_mass_spectrometer_models', 'read'::authz.list_verb)));

CREATE POLICY commercial_mass_spectrometer_models_bot_insert ON commercial_mass_spectrometer_models AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('commercial_mass_spectrometer_models', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_mass_spectrometer_models', 'read'::authz.list_verb)));

CREATE POLICY commercial_mass_spectrometer_models_bot_update ON commercial_mass_spectrometer_models AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('commercial_mass_spectrometer_models', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_mass_spectrometer_models', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('commercial_mass_spectrometer_models', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_mass_spectrometer_models', 'read'::authz.list_verb)));

CREATE POLICY commercial_mass_spectrometer_models_bot_delete ON commercial_mass_spectrometer_models AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('commercial_mass_spectrometer_models', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_mass_spectrometer_models', 'read'::authz.list_verb)));

CREATE POLICY commercial_personal_protective_equipment_lots_bot_block ON commercial_personal_protective_equipment_lots AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY commercial_personal_protective_equipment_lots_delegated_consent ON commercial_personal_protective_equipment_lots AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY commercial_personal_protective_equipment_lots_bot_read ON commercial_personal_protective_equipment_lots AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('commercial_personal_protective_equipment_lots', 'read'::authz.list_verb)));

CREATE POLICY commercial_personal_protective_equipment_lots_bot_insert ON commercial_personal_protective_equipment_lots AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('commercial_personal_protective_equipment_lots', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_personal_protective_equipment_lots', 'read'::authz.list_verb)));

CREATE POLICY commercial_personal_protective_equipment_lots_bot_update ON commercial_personal_protective_equipment_lots AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('commercial_personal_protective_equipment_lots', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_personal_protective_equipment_lots', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('commercial_personal_protective_equipment_lots', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_personal_protective_equipment_lots', 'read'::authz.list_verb)));

CREATE POLICY commercial_personal_protective_equipment_lots_bot_delete ON commercial_personal_protective_equipment_lots AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('commercial_personal_protective_equipment_lots', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_personal_protective_equipment_lots', 'read'::authz.list_verb)));

CREATE POLICY commercial_personal_protective_equipment_models_bot_block ON commercial_personal_protective_equipment_models AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY commercial_personal_protective_equipment_models_delegated_consent ON commercial_personal_protective_equipment_models AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY commercial_personal_protective_equipment_models_bot_read ON commercial_personal_protective_equipment_models AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('commercial_personal_protective_equipment_models', 'read'::authz.list_verb)));

CREATE POLICY commercial_personal_protective_equipment_models_bot_insert ON commercial_personal_protective_equipment_models AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('commercial_personal_protective_equipment_models', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_personal_protective_equipment_models', 'read'::authz.list_verb)));

CREATE POLICY commercial_personal_protective_equipment_models_bot_update ON commercial_personal_protective_equipment_models AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('commercial_personal_protective_equipment_models', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_personal_protective_equipment_models', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('commercial_personal_protective_equipment_models', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_personal_protective_equipment_models', 'read'::authz.list_verb)));

CREATE POLICY commercial_personal_protective_equipment_models_bot_delete ON commercial_personal_protective_equipment_models AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('commercial_personal_protective_equipment_models', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_personal_protective_equipment_models', 'read'::authz.list_verb)));

CREATE POLICY commercial_phone_device_lots_bot_block ON commercial_phone_device_lots AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY commercial_phone_device_lots_delegated_consent ON commercial_phone_device_lots AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY commercial_phone_device_lots_bot_read ON commercial_phone_device_lots AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('commercial_phone_device_lots', 'read'::authz.list_verb)));

CREATE POLICY commercial_phone_device_lots_bot_insert ON commercial_phone_device_lots AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('commercial_phone_device_lots', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_phone_device_lots', 'read'::authz.list_verb)));

CREATE POLICY commercial_phone_device_lots_bot_update ON commercial_phone_device_lots AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('commercial_phone_device_lots', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_phone_device_lots', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('commercial_phone_device_lots', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_phone_device_lots', 'read'::authz.list_verb)));

CREATE POLICY commercial_phone_device_lots_bot_delete ON commercial_phone_device_lots AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('commercial_phone_device_lots', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_phone_device_lots', 'read'::authz.list_verb)));

CREATE POLICY commercial_phone_device_models_bot_block ON commercial_phone_device_models AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY commercial_phone_device_models_delegated_consent ON commercial_phone_device_models AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY commercial_phone_device_models_bot_read ON commercial_phone_device_models AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('commercial_phone_device_models', 'read'::authz.list_verb)));

CREATE POLICY commercial_phone_device_models_bot_insert ON commercial_phone_device_models AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('commercial_phone_device_models', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_phone_device_models', 'read'::authz.list_verb)));

CREATE POLICY commercial_phone_device_models_bot_update ON commercial_phone_device_models AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('commercial_phone_device_models', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_phone_device_models', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('commercial_phone_device_models', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_phone_device_models', 'read'::authz.list_verb)));

CREATE POLICY commercial_phone_device_models_bot_delete ON commercial_phone_device_models AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('commercial_phone_device_models', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_phone_device_models', 'read'::authz.list_verb)));

CREATE POLICY commercial_pipette_tip_lots_bot_block ON commercial_pipette_tip_lots AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY commercial_pipette_tip_lots_delegated_consent ON commercial_pipette_tip_lots AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY commercial_pipette_tip_lots_bot_read ON commercial_pipette_tip_lots AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('commercial_pipette_tip_lots', 'read'::authz.list_verb)));

CREATE POLICY commercial_pipette_tip_lots_bot_insert ON commercial_pipette_tip_lots AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('commercial_pipette_tip_lots', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_pipette_tip_lots', 'read'::authz.list_verb)));

CREATE POLICY commercial_pipette_tip_lots_bot_update ON commercial_pipette_tip_lots AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('commercial_pipette_tip_lots', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_pipette_tip_lots', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('commercial_pipette_tip_lots', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_pipette_tip_lots', 'read'::authz.list_verb)));

CREATE POLICY commercial_pipette_tip_lots_bot_delete ON commercial_pipette_tip_lots AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('commercial_pipette_tip_lots', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_pipette_tip_lots', 'read'::authz.list_verb)));

CREATE POLICY commercial_pipette_tip_models_bot_block ON commercial_pipette_tip_models AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY commercial_pipette_tip_models_delegated_consent ON commercial_pipette_tip_models AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY commercial_pipette_tip_models_bot_read ON commercial_pipette_tip_models AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('commercial_pipette_tip_models', 'read'::authz.list_verb)));

CREATE POLICY commercial_pipette_tip_models_bot_insert ON commercial_pipette_tip_models AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('commercial_pipette_tip_models', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_pipette_tip_models', 'read'::authz.list_verb)));

CREATE POLICY commercial_pipette_tip_models_bot_update ON commercial_pipette_tip_models AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('commercial_pipette_tip_models', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_pipette_tip_models', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('commercial_pipette_tip_models', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_pipette_tip_models', 'read'::authz.list_verb)));

CREATE POLICY commercial_pipette_tip_models_bot_delete ON commercial_pipette_tip_models AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('commercial_pipette_tip_models', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_pipette_tip_models', 'read'::authz.list_verb)));

CREATE POLICY commercial_product_lots_bot_block ON commercial_product_lots AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY commercial_product_lots_delegated_consent ON commercial_product_lots AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY commercial_product_lots_bot_read ON commercial_product_lots AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('commercial_product_lots', 'read'::authz.list_verb)));

CREATE POLICY commercial_product_lots_bot_insert ON commercial_product_lots AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('commercial_product_lots', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_product_lots', 'read'::authz.list_verb)));

CREATE POLICY commercial_product_lots_bot_update ON commercial_product_lots AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('commercial_product_lots', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_product_lots', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('commercial_product_lots', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_product_lots', 'read'::authz.list_verb)));

CREATE POLICY commercial_product_lots_bot_delete ON commercial_product_lots AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('commercial_product_lots', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_product_lots', 'read'::authz.list_verb)));

CREATE POLICY commercial_products_bot_block ON commercial_products AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY commercial_products_delegated_consent ON commercial_products AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY commercial_products_bot_read ON commercial_products AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('commercial_products', 'read'::authz.list_verb)));

CREATE POLICY commercial_products_bot_insert ON commercial_products AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('commercial_products', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_products', 'read'::authz.list_verb)));

CREATE POLICY commercial_products_bot_update ON commercial_products AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('commercial_products', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_products', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('commercial_products', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_products', 'read'::authz.list_verb)));

CREATE POLICY commercial_products_bot_delete ON commercial_products AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('commercial_products', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_products', 'read'::authz.list_verb)));

CREATE POLICY commercial_volume_measuring_device_lots_bot_block ON commercial_volume_measuring_device_lots AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY commercial_volume_measuring_device_lots_delegated_consent ON commercial_volume_measuring_device_lots AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY commercial_volume_measuring_device_lots_bot_read ON commercial_volume_measuring_device_lots AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('commercial_volume_measuring_device_lots', 'read'::authz.list_verb)));

CREATE POLICY commercial_volume_measuring_device_lots_bot_insert ON commercial_volume_measuring_device_lots AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('commercial_volume_measuring_device_lots', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_volume_measuring_device_lots', 'read'::authz.list_verb)));

CREATE POLICY commercial_volume_measuring_device_lots_bot_update ON commercial_volume_measuring_device_lots AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('commercial_volume_measuring_device_lots', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_volume_measuring_device_lots', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('commercial_volume_measuring_device_lots', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_volume_measuring_device_lots', 'read'::authz.list_verb)));

CREATE POLICY commercial_volume_measuring_device_lots_bot_delete ON commercial_volume_measuring_device_lots AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('commercial_volume_measuring_device_lots', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_volume_measuring_device_lots', 'read'::authz.list_verb)));

CREATE POLICY commercial_volume_measuring_device_models_bot_block ON commercial_volume_measuring_device_models AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY commercial_volume_measuring_device_models_delegated_consent ON commercial_volume_measuring_device_models AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY commercial_volume_measuring_device_models_bot_read ON commercial_volume_measuring_device_models AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('commercial_volume_measuring_device_models', 'read'::authz.list_verb)));

CREATE POLICY commercial_volume_measuring_device_models_bot_insert ON commercial_volume_measuring_device_models AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('commercial_volume_measuring_device_models', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_volume_measuring_device_models', 'read'::authz.list_verb)));

CREATE POLICY commercial_volume_measuring_device_models_bot_update ON commercial_volume_measuring_device_models AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('commercial_volume_measuring_device_models', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_volume_measuring_device_models', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('commercial_volume_measuring_device_models', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_volume_measuring_device_models', 'read'::authz.list_verb)));

CREATE POLICY commercial_volume_measuring_device_models_bot_delete ON commercial_volume_measuring_device_models AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('commercial_volume_measuring_device_models', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_volume_measuring_device_models', 'read'::authz.list_verb)));

CREATE POLICY commercial_weighing_device_lots_bot_block ON commercial_weighing_device_lots AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY commercial_weighing_device_lots_delegated_consent ON commercial_weighing_device_lots AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY commercial_weighing_device_lots_bot_read ON commercial_weighing_device_lots AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('commercial_weighing_device_lots', 'read'::authz.list_verb)));

CREATE POLICY commercial_weighing_device_lots_bot_insert ON commercial_weighing_device_lots AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('commercial_weighing_device_lots', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_weighing_device_lots', 'read'::authz.list_verb)));

CREATE POLICY commercial_weighing_device_lots_bot_update ON commercial_weighing_device_lots AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('commercial_weighing_device_lots', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_weighing_device_lots', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('commercial_weighing_device_lots', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_weighing_device_lots', 'read'::authz.list_verb)));

CREATE POLICY commercial_weighing_device_lots_bot_delete ON commercial_weighing_device_lots AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('commercial_weighing_device_lots', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_weighing_device_lots', 'read'::authz.list_verb)));

CREATE POLICY commercial_weighing_device_models_bot_block ON commercial_weighing_device_models AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY commercial_weighing_device_models_delegated_consent ON commercial_weighing_device_models AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY commercial_weighing_device_models_bot_read ON commercial_weighing_device_models AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('commercial_weighing_device_models', 'read'::authz.list_verb)));

CREATE POLICY commercial_weighing_device_models_bot_insert ON commercial_weighing_device_models AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('commercial_weighing_device_models', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_weighing_device_models', 'read'::authz.list_verb)));

CREATE POLICY commercial_weighing_device_models_bot_update ON commercial_weighing_device_models AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('commercial_weighing_device_models', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_weighing_device_models', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('commercial_weighing_device_models', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_weighing_device_models', 'read'::authz.list_verb)));

CREATE POLICY commercial_weighing_device_models_bot_delete ON commercial_weighing_device_models AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('commercial_weighing_device_models', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('commercial_weighing_device_models', 'read'::authz.list_verb)));

CREATE POLICY container_compatibility_rules_bot_block ON container_compatibility_rules AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY container_compatibility_rules_delegated_consent ON container_compatibility_rules AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY container_compatibility_rules_bot_read ON container_compatibility_rules AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('container_compatibility_rules', 'read'::authz.list_verb)));

CREATE POLICY container_compatibility_rules_bot_insert ON container_compatibility_rules AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('container_compatibility_rules', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('container_compatibility_rules', 'read'::authz.list_verb)));

CREATE POLICY container_compatibility_rules_bot_update ON container_compatibility_rules AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('container_compatibility_rules', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('container_compatibility_rules', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('container_compatibility_rules', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('container_compatibility_rules', 'read'::authz.list_verb)));

CREATE POLICY container_compatibility_rules_bot_delete ON container_compatibility_rules AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('container_compatibility_rules', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('container_compatibility_rules', 'read'::authz.list_verb)));

CREATE POLICY container_models_bot_block ON container_models AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY container_models_delegated_consent ON container_models AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY container_models_bot_read ON container_models AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('container_models', 'read'::authz.list_verb)));

CREATE POLICY container_models_bot_insert ON container_models AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('container_models', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('container_models', 'read'::authz.list_verb)));

CREATE POLICY container_models_bot_update ON container_models AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('container_models', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('container_models', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('container_models', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('container_models', 'read'::authz.list_verb)));

CREATE POLICY container_models_bot_delete ON container_models AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('container_models', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('container_models', 'read'::authz.list_verb)));

CREATE POLICY container_occupancies_bot_block ON container_occupancies AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY container_occupancies_delegated_consent ON container_occupancies AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY container_occupancies_bot_read ON container_occupancies AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('container_occupancies', 'read'::authz.list_verb)));

CREATE POLICY container_occupancies_bot_insert ON container_occupancies AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('container_occupancies', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('container_occupancies', 'read'::authz.list_verb)));

CREATE POLICY container_occupancies_bot_update ON container_occupancies AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('container_occupancies', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('container_occupancies', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('container_occupancies', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('container_occupancies', 'read'::authz.list_verb)));

CREATE POLICY container_occupancies_bot_delete ON container_occupancies AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('container_occupancies', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('container_occupancies', 'read'::authz.list_verb)));

CREATE POLICY container_sealer_models_bot_block ON container_sealer_models AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY container_sealer_models_delegated_consent ON container_sealer_models AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY container_sealer_models_bot_read ON container_sealer_models AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('container_sealer_models', 'read'::authz.list_verb)));

CREATE POLICY container_sealer_models_bot_insert ON container_sealer_models AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('container_sealer_models', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('container_sealer_models', 'read'::authz.list_verb)));

CREATE POLICY container_sealer_models_bot_update ON container_sealer_models AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('container_sealer_models', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('container_sealer_models', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('container_sealer_models', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('container_sealer_models', 'read'::authz.list_verb)));

CREATE POLICY container_sealer_models_bot_delete ON container_sealer_models AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('container_sealer_models', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('container_sealer_models', 'read'::authz.list_verb)));

CREATE POLICY container_sealing_procedure_templates_bot_block ON container_sealing_procedure_templates AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY container_sealing_procedure_templates_delegated_consent ON container_sealing_procedure_templates AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY container_sealing_procedure_templates_bot_read ON container_sealing_procedure_templates AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('container_sealing_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY container_sealing_procedure_templates_bot_insert ON container_sealing_procedure_templates AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('container_sealing_procedure_templates', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('container_sealing_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY container_sealing_procedure_templates_bot_update ON container_sealing_procedure_templates AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('container_sealing_procedure_templates', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('container_sealing_procedure_templates', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('container_sealing_procedure_templates', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('container_sealing_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY container_sealing_procedure_templates_bot_delete ON container_sealing_procedure_templates AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('container_sealing_procedure_templates', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('container_sealing_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY container_sealing_procedures_bot_block ON container_sealing_procedures AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY container_sealing_procedures_delegated_consent ON container_sealing_procedures AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY container_sealing_procedures_bot_read ON container_sealing_procedures AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('container_sealing_procedures', 'read'::authz.list_verb)));

CREATE POLICY container_sealing_procedures_bot_insert ON container_sealing_procedures AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('container_sealing_procedures', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('container_sealing_procedures', 'read'::authz.list_verb)));

CREATE POLICY container_sealing_procedures_bot_update ON container_sealing_procedures AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('container_sealing_procedures', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('container_sealing_procedures', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('container_sealing_procedures', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('container_sealing_procedures', 'read'::authz.list_verb)));

CREATE POLICY container_sealing_procedures_bot_delete ON container_sealing_procedures AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('container_sealing_procedures', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('container_sealing_procedures', 'read'::authz.list_verb)));

CREATE POLICY containers_bot_block ON containers AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY containers_delegated_consent ON containers AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY containers_bot_read ON containers AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('containers', 'read'::authz.list_verb)));

CREATE POLICY containers_bot_insert ON containers AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('containers', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('containers', 'read'::authz.list_verb)));

CREATE POLICY containers_bot_update ON containers AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('containers', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('containers', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('containers', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('containers', 'read'::authz.list_verb)));

CREATE POLICY containers_bot_delete ON containers AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('containers', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('containers', 'read'::authz.list_verb)));

CREATE POLICY digital_asset_models_bot_block ON digital_asset_models AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY digital_asset_models_delegated_consent ON digital_asset_models AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY digital_asset_models_bot_read ON digital_asset_models AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('digital_asset_models', 'read'::authz.list_verb)));

CREATE POLICY digital_asset_models_bot_insert ON digital_asset_models AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('digital_asset_models', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('digital_asset_models', 'read'::authz.list_verb)));

CREATE POLICY digital_asset_models_bot_update ON digital_asset_models AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('digital_asset_models', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('digital_asset_models', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('digital_asset_models', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('digital_asset_models', 'read'::authz.list_verb)));

CREATE POLICY digital_asset_models_bot_delete ON digital_asset_models AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('digital_asset_models', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('digital_asset_models', 'read'::authz.list_verb)));

CREATE POLICY digital_assets_bot_block ON digital_assets AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY digital_assets_delegated_consent ON digital_assets AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY digital_assets_bot_read ON digital_assets AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('digital_assets', 'read'::authz.list_verb)));

CREATE POLICY digital_assets_bot_insert ON digital_assets AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('digital_assets', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('digital_assets', 'read'::authz.list_verb)));

CREATE POLICY digital_assets_bot_update ON digital_assets AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('digital_assets', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('digital_assets', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('digital_assets', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('digital_assets', 'read'::authz.list_verb)));

CREATE POLICY digital_assets_bot_delete ON digital_assets AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('digital_assets', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('digital_assets', 'read'::authz.list_verb)));

CREATE POLICY disposal_procedure_templates_bot_block ON disposal_procedure_templates AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY disposal_procedure_templates_delegated_consent ON disposal_procedure_templates AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY disposal_procedure_templates_bot_read ON disposal_procedure_templates AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('disposal_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY disposal_procedure_templates_bot_insert ON disposal_procedure_templates AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('disposal_procedure_templates', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('disposal_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY disposal_procedure_templates_bot_update ON disposal_procedure_templates AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('disposal_procedure_templates', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('disposal_procedure_templates', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('disposal_procedure_templates', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('disposal_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY disposal_procedure_templates_bot_delete ON disposal_procedure_templates AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('disposal_procedure_templates', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('disposal_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY disposal_procedures_bot_block ON disposal_procedures AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY disposal_procedures_delegated_consent ON disposal_procedures AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY disposal_procedures_bot_read ON disposal_procedures AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('disposal_procedures', 'read'::authz.list_verb)));

CREATE POLICY disposal_procedures_bot_insert ON disposal_procedures AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('disposal_procedures', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('disposal_procedures', 'read'::authz.list_verb)));

CREATE POLICY disposal_procedures_bot_update ON disposal_procedures AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('disposal_procedures', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('disposal_procedures', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('disposal_procedures', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('disposal_procedures', 'read'::authz.list_verb)));

CREATE POLICY disposal_procedures_bot_delete ON disposal_procedures AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('disposal_procedures', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('disposal_procedures', 'read'::authz.list_verb)));

CREATE POLICY fractioning_procedure_templates_bot_block ON fractioning_procedure_templates AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY fractioning_procedure_templates_delegated_consent ON fractioning_procedure_templates AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY fractioning_procedure_templates_bot_read ON fractioning_procedure_templates AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('fractioning_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY fractioning_procedure_templates_bot_insert ON fractioning_procedure_templates AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('fractioning_procedure_templates', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('fractioning_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY fractioning_procedure_templates_bot_update ON fractioning_procedure_templates AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('fractioning_procedure_templates', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('fractioning_procedure_templates', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('fractioning_procedure_templates', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('fractioning_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY fractioning_procedure_templates_bot_delete ON fractioning_procedure_templates AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('fractioning_procedure_templates', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('fractioning_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY fractioning_procedures_bot_block ON fractioning_procedures AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY fractioning_procedures_delegated_consent ON fractioning_procedures AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY fractioning_procedures_bot_read ON fractioning_procedures AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('fractioning_procedures', 'read'::authz.list_verb)));

CREATE POLICY fractioning_procedures_bot_insert ON fractioning_procedures AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('fractioning_procedures', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('fractioning_procedures', 'read'::authz.list_verb)));

CREATE POLICY fractioning_procedures_bot_update ON fractioning_procedures AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('fractioning_procedures', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('fractioning_procedures', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('fractioning_procedures', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('fractioning_procedures', 'read'::authz.list_verb)));

CREATE POLICY fractioning_procedures_bot_delete ON fractioning_procedures AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('fractioning_procedures', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('fractioning_procedures', 'read'::authz.list_verb)));

CREATE POLICY freeze_dryer_models_bot_block ON freeze_dryer_models AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY freeze_dryer_models_delegated_consent ON freeze_dryer_models AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY freeze_dryer_models_bot_read ON freeze_dryer_models AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('freeze_dryer_models', 'read'::authz.list_verb)));

CREATE POLICY freeze_dryer_models_bot_insert ON freeze_dryer_models AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('freeze_dryer_models', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('freeze_dryer_models', 'read'::authz.list_verb)));

CREATE POLICY freeze_dryer_models_bot_update ON freeze_dryer_models AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('freeze_dryer_models', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('freeze_dryer_models', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('freeze_dryer_models', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('freeze_dryer_models', 'read'::authz.list_verb)));

CREATE POLICY freeze_dryer_models_bot_delete ON freeze_dryer_models AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('freeze_dryer_models', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('freeze_dryer_models', 'read'::authz.list_verb)));

CREATE POLICY freeze_dryers_bot_block ON freeze_dryers AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY freeze_dryers_delegated_consent ON freeze_dryers AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY freeze_dryers_bot_read ON freeze_dryers AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('freeze_dryers', 'read'::authz.list_verb)));

CREATE POLICY freeze_dryers_bot_insert ON freeze_dryers AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('freeze_dryers', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('freeze_dryers', 'read'::authz.list_verb)));

CREATE POLICY freeze_dryers_bot_update ON freeze_dryers AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('freeze_dryers', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('freeze_dryers', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('freeze_dryers', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('freeze_dryers', 'read'::authz.list_verb)));

CREATE POLICY freeze_dryers_bot_delete ON freeze_dryers AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('freeze_dryers', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('freeze_dryers', 'read'::authz.list_verb)));

CREATE POLICY freeze_drying_procedure_templates_bot_block ON freeze_drying_procedure_templates AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY freeze_drying_procedure_templates_delegated_consent ON freeze_drying_procedure_templates AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY freeze_drying_procedure_templates_bot_read ON freeze_drying_procedure_templates AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('freeze_drying_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY freeze_drying_procedure_templates_bot_insert ON freeze_drying_procedure_templates AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('freeze_drying_procedure_templates', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('freeze_drying_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY freeze_drying_procedure_templates_bot_update ON freeze_drying_procedure_templates AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('freeze_drying_procedure_templates', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('freeze_drying_procedure_templates', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('freeze_drying_procedure_templates', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('freeze_drying_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY freeze_drying_procedure_templates_bot_delete ON freeze_drying_procedure_templates AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('freeze_drying_procedure_templates', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('freeze_drying_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY freeze_drying_procedures_bot_block ON freeze_drying_procedures AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY freeze_drying_procedures_delegated_consent ON freeze_drying_procedures AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY freeze_drying_procedures_bot_read ON freeze_drying_procedures AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('freeze_drying_procedures', 'read'::authz.list_verb)));

CREATE POLICY freeze_drying_procedures_bot_insert ON freeze_drying_procedures AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('freeze_drying_procedures', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('freeze_drying_procedures', 'read'::authz.list_verb)));

CREATE POLICY freeze_drying_procedures_bot_update ON freeze_drying_procedures AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('freeze_drying_procedures', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('freeze_drying_procedures', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('freeze_drying_procedures', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('freeze_drying_procedures', 'read'::authz.list_verb)));

CREATE POLICY freeze_drying_procedures_bot_delete ON freeze_drying_procedures AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('freeze_drying_procedures', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('freeze_drying_procedures', 'read'::authz.list_verb)));

CREATE POLICY freezer_models_bot_block ON freezer_models AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY freezer_models_delegated_consent ON freezer_models AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY freezer_models_bot_read ON freezer_models AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('freezer_models', 'read'::authz.list_verb)));

CREATE POLICY freezer_models_bot_insert ON freezer_models AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('freezer_models', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('freezer_models', 'read'::authz.list_verb)));

CREATE POLICY freezer_models_bot_update ON freezer_models AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('freezer_models', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('freezer_models', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('freezer_models', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('freezer_models', 'read'::authz.list_verb)));

CREATE POLICY freezer_models_bot_delete ON freezer_models AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('freezer_models', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('freezer_models', 'read'::authz.list_verb)));

CREATE POLICY freezers_bot_block ON freezers AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY freezers_delegated_consent ON freezers AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY freezers_bot_read ON freezers AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('freezers', 'read'::authz.list_verb)));

CREATE POLICY freezers_bot_insert ON freezers AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('freezers', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('freezers', 'read'::authz.list_verb)));

CREATE POLICY freezers_bot_update ON freezers AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('freezers', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('freezers', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('freezers', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('freezers', 'read'::authz.list_verb)));

CREATE POLICY freezers_bot_delete ON freezers AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('freezers', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('freezers', 'read'::authz.list_verb)));

CREATE POLICY freezing_procedure_templates_bot_block ON freezing_procedure_templates AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY freezing_procedure_templates_delegated_consent ON freezing_procedure_templates AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY freezing_procedure_templates_bot_read ON freezing_procedure_templates AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('freezing_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY freezing_procedure_templates_bot_insert ON freezing_procedure_templates AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('freezing_procedure_templates', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('freezing_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY freezing_procedure_templates_bot_update ON freezing_procedure_templates AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('freezing_procedure_templates', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('freezing_procedure_templates', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('freezing_procedure_templates', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('freezing_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY freezing_procedure_templates_bot_delete ON freezing_procedure_templates AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('freezing_procedure_templates', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('freezing_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY freezing_procedures_bot_block ON freezing_procedures AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY freezing_procedures_delegated_consent ON freezing_procedures AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY freezing_procedures_bot_read ON freezing_procedures AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('freezing_procedures', 'read'::authz.list_verb)));

CREATE POLICY freezing_procedures_bot_insert ON freezing_procedures AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('freezing_procedures', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('freezing_procedures', 'read'::authz.list_verb)));

CREATE POLICY freezing_procedures_bot_update ON freezing_procedures AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('freezing_procedures', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('freezing_procedures', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('freezing_procedures', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('freezing_procedures', 'read'::authz.list_verb)));

CREATE POLICY freezing_procedures_bot_delete ON freezing_procedures AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('freezing_procedures', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('freezing_procedures', 'read'::authz.list_verb)));

CREATE POLICY geopositioning_device_models_bot_block ON geopositioning_device_models AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY geopositioning_device_models_delegated_consent ON geopositioning_device_models AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY geopositioning_device_models_bot_read ON geopositioning_device_models AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('geopositioning_device_models', 'read'::authz.list_verb)));

CREATE POLICY geopositioning_device_models_bot_insert ON geopositioning_device_models AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('geopositioning_device_models', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('geopositioning_device_models', 'read'::authz.list_verb)));

CREATE POLICY geopositioning_device_models_bot_update ON geopositioning_device_models AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('geopositioning_device_models', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('geopositioning_device_models', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('geopositioning_device_models', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('geopositioning_device_models', 'read'::authz.list_verb)));

CREATE POLICY geopositioning_device_models_bot_delete ON geopositioning_device_models AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('geopositioning_device_models', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('geopositioning_device_models', 'read'::authz.list_verb)));

CREATE POLICY geopositioning_devices_bot_block ON geopositioning_devices AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY geopositioning_devices_delegated_consent ON geopositioning_devices AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY geopositioning_devices_bot_read ON geopositioning_devices AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('geopositioning_devices', 'read'::authz.list_verb)));

CREATE POLICY geopositioning_devices_bot_insert ON geopositioning_devices AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('geopositioning_devices', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('geopositioning_devices', 'read'::authz.list_verb)));

CREATE POLICY geopositioning_devices_bot_update ON geopositioning_devices AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('geopositioning_devices', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('geopositioning_devices', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('geopositioning_devices', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('geopositioning_devices', 'read'::authz.list_verb)));

CREATE POLICY geopositioning_devices_bot_delete ON geopositioning_devices AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('geopositioning_devices', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('geopositioning_devices', 'read'::authz.list_verb)));

CREATE POLICY geopositioning_procedure_templates_bot_block ON geopositioning_procedure_templates AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY geopositioning_procedure_templates_delegated_consent ON geopositioning_procedure_templates AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY geopositioning_procedure_templates_bot_read ON geopositioning_procedure_templates AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('geopositioning_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY geopositioning_procedure_templates_bot_insert ON geopositioning_procedure_templates AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('geopositioning_procedure_templates', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('geopositioning_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY geopositioning_procedure_templates_bot_update ON geopositioning_procedure_templates AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('geopositioning_procedure_templates', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('geopositioning_procedure_templates', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('geopositioning_procedure_templates', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('geopositioning_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY geopositioning_procedure_templates_bot_delete ON geopositioning_procedure_templates AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('geopositioning_procedure_templates', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('geopositioning_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY geopositioning_procedures_bot_block ON geopositioning_procedures AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY geopositioning_procedures_delegated_consent ON geopositioning_procedures AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY geopositioning_procedures_bot_read ON geopositioning_procedures AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('geopositioning_procedures', 'read'::authz.list_verb)));

CREATE POLICY geopositioning_procedures_bot_insert ON geopositioning_procedures AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('geopositioning_procedures', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('geopositioning_procedures', 'read'::authz.list_verb)));

CREATE POLICY geopositioning_procedures_bot_update ON geopositioning_procedures AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('geopositioning_procedures', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('geopositioning_procedures', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('geopositioning_procedures', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('geopositioning_procedures', 'read'::authz.list_verb)));

CREATE POLICY geopositioning_procedures_bot_delete ON geopositioning_procedures AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('geopositioning_procedures', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('geopositioning_procedures', 'read'::authz.list_verb)));

CREATE POLICY harvesting_procedure_templates_bot_block ON harvesting_procedure_templates AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY harvesting_procedure_templates_delegated_consent ON harvesting_procedure_templates AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY harvesting_procedure_templates_bot_read ON harvesting_procedure_templates AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('harvesting_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY harvesting_procedure_templates_bot_insert ON harvesting_procedure_templates AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('harvesting_procedure_templates', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('harvesting_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY harvesting_procedure_templates_bot_update ON harvesting_procedure_templates AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('harvesting_procedure_templates', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('harvesting_procedure_templates', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('harvesting_procedure_templates', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('harvesting_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY harvesting_procedure_templates_bot_delete ON harvesting_procedure_templates AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('harvesting_procedure_templates', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('harvesting_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY harvesting_procedures_bot_block ON harvesting_procedures AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY harvesting_procedures_delegated_consent ON harvesting_procedures AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY harvesting_procedures_bot_read ON harvesting_procedures AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('harvesting_procedures', 'read'::authz.list_verb)));

CREATE POLICY harvesting_procedures_bot_insert ON harvesting_procedures AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('harvesting_procedures', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('harvesting_procedures', 'read'::authz.list_verb)));

CREATE POLICY harvesting_procedures_bot_update ON harvesting_procedures AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('harvesting_procedures', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('harvesting_procedures', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('harvesting_procedures', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('harvesting_procedures', 'read'::authz.list_verb)));

CREATE POLICY harvesting_procedures_bot_delete ON harvesting_procedures AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('harvesting_procedures', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('harvesting_procedures', 'read'::authz.list_verb)));

CREATE POLICY marker_models_bot_block ON marker_models AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY marker_models_delegated_consent ON marker_models AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY marker_models_bot_read ON marker_models AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('marker_models', 'read'::authz.list_verb)));

CREATE POLICY marker_models_bot_insert ON marker_models AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('marker_models', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('marker_models', 'read'::authz.list_verb)));

CREATE POLICY marker_models_bot_update ON marker_models AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('marker_models', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('marker_models', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('marker_models', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('marker_models', 'read'::authz.list_verb)));

CREATE POLICY marker_models_bot_delete ON marker_models AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('marker_models', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('marker_models', 'read'::authz.list_verb)));

CREATE POLICY markers_bot_block ON markers AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY markers_delegated_consent ON markers AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY markers_bot_read ON markers AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('markers', 'read'::authz.list_verb)));

CREATE POLICY markers_bot_insert ON markers AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('markers', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('markers', 'read'::authz.list_verb)));

CREATE POLICY markers_bot_update ON markers AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('markers', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('markers', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('markers', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('markers', 'read'::authz.list_verb)));

CREATE POLICY markers_bot_delete ON markers AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('markers', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('markers', 'read'::authz.list_verb)));

CREATE POLICY mass_spectrometer_models_bot_block ON mass_spectrometer_models AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY mass_spectrometer_models_delegated_consent ON mass_spectrometer_models AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY mass_spectrometer_models_bot_read ON mass_spectrometer_models AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('mass_spectrometer_models', 'read'::authz.list_verb)));

CREATE POLICY mass_spectrometer_models_bot_insert ON mass_spectrometer_models AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('mass_spectrometer_models', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('mass_spectrometer_models', 'read'::authz.list_verb)));

CREATE POLICY mass_spectrometer_models_bot_update ON mass_spectrometer_models AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('mass_spectrometer_models', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('mass_spectrometer_models', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('mass_spectrometer_models', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('mass_spectrometer_models', 'read'::authz.list_verb)));

CREATE POLICY mass_spectrometer_models_bot_delete ON mass_spectrometer_models AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('mass_spectrometer_models', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('mass_spectrometer_models', 'read'::authz.list_verb)));

CREATE POLICY mass_spectrometers_bot_block ON mass_spectrometers AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY mass_spectrometers_delegated_consent ON mass_spectrometers AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY mass_spectrometers_bot_read ON mass_spectrometers AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('mass_spectrometers', 'read'::authz.list_verb)));

CREATE POLICY mass_spectrometers_bot_insert ON mass_spectrometers AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('mass_spectrometers', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('mass_spectrometers', 'read'::authz.list_verb)));

CREATE POLICY mass_spectrometers_bot_update ON mass_spectrometers AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('mass_spectrometers', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('mass_spectrometers', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('mass_spectrometers', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('mass_spectrometers', 'read'::authz.list_verb)));

CREATE POLICY mass_spectrometers_bot_delete ON mass_spectrometers AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('mass_spectrometers', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('mass_spectrometers', 'read'::authz.list_verb)));

CREATE POLICY move_exits_bot_block ON move_exits AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY move_exits_delegated_consent ON move_exits AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY move_exits_bot_read ON move_exits AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('move_exits', 'read'::authz.list_verb)));

CREATE POLICY move_exits_bot_insert ON move_exits AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('move_exits', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('move_exits', 'read'::authz.list_verb)));

CREATE POLICY move_exits_bot_update ON move_exits AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('move_exits', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('move_exits', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('move_exits', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('move_exits', 'read'::authz.list_verb)));

CREATE POLICY move_exits_bot_delete ON move_exits AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('move_exits', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('move_exits', 'read'::authz.list_verb)));

CREATE POLICY packaging_models_bot_block ON packaging_models AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY packaging_models_delegated_consent ON packaging_models AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY packaging_models_bot_read ON packaging_models AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('packaging_models', 'read'::authz.list_verb)));

CREATE POLICY packaging_models_bot_insert ON packaging_models AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('packaging_models', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('packaging_models', 'read'::authz.list_verb)));

CREATE POLICY packaging_models_bot_update ON packaging_models AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('packaging_models', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('packaging_models', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('packaging_models', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('packaging_models', 'read'::authz.list_verb)));

CREATE POLICY packaging_models_bot_delete ON packaging_models AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('packaging_models', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('packaging_models', 'read'::authz.list_verb)));

CREATE POLICY packaging_procedure_templates_bot_block ON packaging_procedure_templates AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY packaging_procedure_templates_delegated_consent ON packaging_procedure_templates AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY packaging_procedure_templates_bot_read ON packaging_procedure_templates AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('packaging_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY packaging_procedure_templates_bot_insert ON packaging_procedure_templates AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('packaging_procedure_templates', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('packaging_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY packaging_procedure_templates_bot_update ON packaging_procedure_templates AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('packaging_procedure_templates', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('packaging_procedure_templates', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('packaging_procedure_templates', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('packaging_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY packaging_procedure_templates_bot_delete ON packaging_procedure_templates AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('packaging_procedure_templates', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('packaging_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY packaging_procedures_bot_block ON packaging_procedures AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY packaging_procedures_delegated_consent ON packaging_procedures AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY packaging_procedures_bot_read ON packaging_procedures AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('packaging_procedures', 'read'::authz.list_verb)));

CREATE POLICY packaging_procedures_bot_insert ON packaging_procedures AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('packaging_procedures', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('packaging_procedures', 'read'::authz.list_verb)));

CREATE POLICY packaging_procedures_bot_update ON packaging_procedures AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('packaging_procedures', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('packaging_procedures', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('packaging_procedures', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('packaging_procedures', 'read'::authz.list_verb)));

CREATE POLICY packaging_procedures_bot_delete ON packaging_procedures AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('packaging_procedures', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('packaging_procedures', 'read'::authz.list_verb)));

CREATE POLICY panel_models_bot_block ON panel_models AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY panel_models_delegated_consent ON panel_models AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY panel_models_bot_read ON panel_models AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('panel_models', 'read'::authz.list_verb)));

CREATE POLICY panel_models_bot_insert ON panel_models AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('panel_models', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('panel_models', 'read'::authz.list_verb)));

CREATE POLICY panel_models_bot_update ON panel_models AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('panel_models', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('panel_models', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('panel_models', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('panel_models', 'read'::authz.list_verb)));

CREATE POLICY panel_models_bot_delete ON panel_models AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('panel_models', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('panel_models', 'read'::authz.list_verb)));

CREATE POLICY panels_bot_block ON panels AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY panels_delegated_consent ON panels AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY panels_bot_read ON panels AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('panels', 'read'::authz.list_verb)));

CREATE POLICY panels_bot_insert ON panels AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('panels', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('panels', 'read'::authz.list_verb)));

CREATE POLICY panels_bot_update ON panels AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('panels', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('panels', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('panels', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('panels', 'read'::authz.list_verb)));

CREATE POLICY panels_bot_delete ON panels AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('panels', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('panels', 'read'::authz.list_verb)));

CREATE POLICY parameter_value_kinds_bot_block ON parameter_value_kinds AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY parameter_value_kinds_delegated_consent ON parameter_value_kinds AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY parameter_value_kinds_bot_read ON parameter_value_kinds AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('parameter_value_kinds', 'read'::authz.list_verb)));

CREATE POLICY parameter_value_kinds_bot_insert ON parameter_value_kinds AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('parameter_value_kinds', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('parameter_value_kinds', 'read'::authz.list_verb)));

CREATE POLICY parameter_value_kinds_bot_update ON parameter_value_kinds AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('parameter_value_kinds', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('parameter_value_kinds', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('parameter_value_kinds', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('parameter_value_kinds', 'read'::authz.list_verb)));

CREATE POLICY parameter_value_kinds_bot_delete ON parameter_value_kinds AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('parameter_value_kinds', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('parameter_value_kinds', 'read'::authz.list_verb)));

CREATE POLICY personal_protective_equipment_models_bot_block ON personal_protective_equipment_models AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY personal_protective_equipment_models_delegated_consent ON personal_protective_equipment_models AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY personal_protective_equipment_models_bot_read ON personal_protective_equipment_models AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('personal_protective_equipment_models', 'read'::authz.list_verb)));

CREATE POLICY personal_protective_equipment_models_bot_insert ON personal_protective_equipment_models AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('personal_protective_equipment_models', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('personal_protective_equipment_models', 'read'::authz.list_verb)));

CREATE POLICY personal_protective_equipment_models_bot_update ON personal_protective_equipment_models AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('personal_protective_equipment_models', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('personal_protective_equipment_models', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('personal_protective_equipment_models', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('personal_protective_equipment_models', 'read'::authz.list_verb)));

CREATE POLICY personal_protective_equipment_models_bot_delete ON personal_protective_equipment_models AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('personal_protective_equipment_models', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('personal_protective_equipment_models', 'read'::authz.list_verb)));

CREATE POLICY personal_protective_equipments_bot_block ON personal_protective_equipments AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY personal_protective_equipments_delegated_consent ON personal_protective_equipments AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY personal_protective_equipments_bot_read ON personal_protective_equipments AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('personal_protective_equipments', 'read'::authz.list_verb)));

CREATE POLICY personal_protective_equipments_bot_insert ON personal_protective_equipments AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('personal_protective_equipments', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('personal_protective_equipments', 'read'::authz.list_verb)));

CREATE POLICY personal_protective_equipments_bot_update ON personal_protective_equipments AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('personal_protective_equipments', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('personal_protective_equipments', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('personal_protective_equipments', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('personal_protective_equipments', 'read'::authz.list_verb)));

CREATE POLICY personal_protective_equipments_bot_delete ON personal_protective_equipments AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('personal_protective_equipments', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('personal_protective_equipments', 'read'::authz.list_verb)));

CREATE POLICY phone_device_models_bot_block ON phone_device_models AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY phone_device_models_delegated_consent ON phone_device_models AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY phone_device_models_bot_read ON phone_device_models AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('phone_device_models', 'read'::authz.list_verb)));

CREATE POLICY phone_device_models_bot_insert ON phone_device_models AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('phone_device_models', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('phone_device_models', 'read'::authz.list_verb)));

CREATE POLICY phone_device_models_bot_update ON phone_device_models AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('phone_device_models', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('phone_device_models', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('phone_device_models', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('phone_device_models', 'read'::authz.list_verb)));

CREATE POLICY phone_device_models_bot_delete ON phone_device_models AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('phone_device_models', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('phone_device_models', 'read'::authz.list_verb)));

CREATE POLICY phone_devices_bot_block ON phone_devices AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY phone_devices_delegated_consent ON phone_devices AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY phone_devices_bot_read ON phone_devices AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('phone_devices', 'read'::authz.list_verb)));

CREATE POLICY phone_devices_bot_insert ON phone_devices AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('phone_devices', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('phone_devices', 'read'::authz.list_verb)));

CREATE POLICY phone_devices_bot_update ON phone_devices AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('phone_devices', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('phone_devices', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('phone_devices', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('phone_devices', 'read'::authz.list_verb)));

CREATE POLICY phone_devices_bot_delete ON phone_devices AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('phone_devices', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('phone_devices', 'read'::authz.list_verb)));

CREATE POLICY photograph_models_bot_block ON photograph_models AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY photograph_models_delegated_consent ON photograph_models AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY photograph_models_bot_read ON photograph_models AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('photograph_models', 'read'::authz.list_verb)));

CREATE POLICY photograph_models_bot_insert ON photograph_models AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('photograph_models', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('photograph_models', 'read'::authz.list_verb)));

CREATE POLICY photograph_models_bot_update ON photograph_models AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('photograph_models', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('photograph_models', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('photograph_models', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('photograph_models', 'read'::authz.list_verb)));

CREATE POLICY photograph_models_bot_delete ON photograph_models AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('photograph_models', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('photograph_models', 'read'::authz.list_verb)));

CREATE POLICY photograph_procedure_templates_bot_block ON photograph_procedure_templates AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY photograph_procedure_templates_delegated_consent ON photograph_procedure_templates AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY photograph_procedure_templates_bot_read ON photograph_procedure_templates AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('photograph_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY photograph_procedure_templates_bot_insert ON photograph_procedure_templates AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('photograph_procedure_templates', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('photograph_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY photograph_procedure_templates_bot_update ON photograph_procedure_templates AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('photograph_procedure_templates', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('photograph_procedure_templates', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('photograph_procedure_templates', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('photograph_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY photograph_procedure_templates_bot_delete ON photograph_procedure_templates AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('photograph_procedure_templates', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('photograph_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY photograph_procedures_bot_block ON photograph_procedures AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY photograph_procedures_delegated_consent ON photograph_procedures AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY photograph_procedures_bot_read ON photograph_procedures AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('photograph_procedures', 'read'::authz.list_verb)));

CREATE POLICY photograph_procedures_bot_insert ON photograph_procedures AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('photograph_procedures', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('photograph_procedures', 'read'::authz.list_verb)));

CREATE POLICY photograph_procedures_bot_update ON photograph_procedures AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('photograph_procedures', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('photograph_procedures', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('photograph_procedures', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('photograph_procedures', 'read'::authz.list_verb)));

CREATE POLICY photograph_procedures_bot_delete ON photograph_procedures AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('photograph_procedures', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('photograph_procedures', 'read'::authz.list_verb)));

CREATE POLICY photographs_bot_block ON photographs AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY photographs_delegated_consent ON photographs AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY photographs_bot_read ON photographs AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('photographs', 'read'::authz.list_verb)));

CREATE POLICY photographs_bot_insert ON photographs AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('photographs', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('photographs', 'read'::authz.list_verb)));

CREATE POLICY photographs_bot_update ON photographs AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('photographs', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('photographs', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('photographs', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('photographs', 'read'::authz.list_verb)));

CREATE POLICY photographs_bot_delete ON photographs AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('photographs', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('photographs', 'read'::authz.list_verb)));

CREATE POLICY physical_asset_models_bot_block ON physical_asset_models AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY physical_asset_models_delegated_consent ON physical_asset_models AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY physical_asset_models_bot_read ON physical_asset_models AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('physical_asset_models', 'read'::authz.list_verb)));

CREATE POLICY physical_asset_models_bot_insert ON physical_asset_models AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('physical_asset_models', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('physical_asset_models', 'read'::authz.list_verb)));

CREATE POLICY physical_asset_models_bot_update ON physical_asset_models AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('physical_asset_models', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('physical_asset_models', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('physical_asset_models', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('physical_asset_models', 'read'::authz.list_verb)));

CREATE POLICY physical_asset_models_bot_delete ON physical_asset_models AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('physical_asset_models', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('physical_asset_models', 'read'::authz.list_verb)));

CREATE POLICY physical_assets_bot_block ON physical_assets AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY physical_assets_delegated_consent ON physical_assets AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY physical_assets_bot_read ON physical_assets AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('physical_assets', 'read'::authz.list_verb)));

CREATE POLICY physical_assets_bot_insert ON physical_assets AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('physical_assets', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('physical_assets', 'read'::authz.list_verb)));

CREATE POLICY physical_assets_bot_update ON physical_assets AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('physical_assets', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('physical_assets', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('physical_assets', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('physical_assets', 'read'::authz.list_verb)));

CREATE POLICY physical_assets_bot_delete ON physical_assets AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('physical_assets', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('physical_assets', 'read'::authz.list_verb)));

CREATE POLICY pipette_tip_models_bot_block ON pipette_tip_models AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY pipette_tip_models_delegated_consent ON pipette_tip_models AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY pipette_tip_models_bot_read ON pipette_tip_models AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('pipette_tip_models', 'read'::authz.list_verb)));

CREATE POLICY pipette_tip_models_bot_insert ON pipette_tip_models AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('pipette_tip_models', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('pipette_tip_models', 'read'::authz.list_verb)));

CREATE POLICY pipette_tip_models_bot_update ON pipette_tip_models AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('pipette_tip_models', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('pipette_tip_models', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('pipette_tip_models', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('pipette_tip_models', 'read'::authz.list_verb)));

CREATE POLICY pipette_tip_models_bot_delete ON pipette_tip_models AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('pipette_tip_models', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('pipette_tip_models', 'read'::authz.list_verb)));

CREATE POLICY pipette_tips_bot_block ON pipette_tips AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY pipette_tips_delegated_consent ON pipette_tips AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY pipette_tips_bot_read ON pipette_tips AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('pipette_tips', 'read'::authz.list_verb)));

CREATE POLICY pipette_tips_bot_insert ON pipette_tips AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('pipette_tips', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('pipette_tips', 'read'::authz.list_verb)));

CREATE POLICY pipette_tips_bot_update ON pipette_tips AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('pipette_tips', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('pipette_tips', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('pipette_tips', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('pipette_tips', 'read'::authz.list_verb)));

CREATE POLICY pipette_tips_bot_delete ON pipette_tips AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('pipette_tips', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('pipette_tips', 'read'::authz.list_verb)));

CREATE POLICY pouring_procedure_templates_bot_block ON pouring_procedure_templates AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY pouring_procedure_templates_delegated_consent ON pouring_procedure_templates AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY pouring_procedure_templates_bot_read ON pouring_procedure_templates AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('pouring_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY pouring_procedure_templates_bot_insert ON pouring_procedure_templates AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('pouring_procedure_templates', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('pouring_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY pouring_procedure_templates_bot_update ON pouring_procedure_templates AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('pouring_procedure_templates', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('pouring_procedure_templates', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('pouring_procedure_templates', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('pouring_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY pouring_procedure_templates_bot_delete ON pouring_procedure_templates AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('pouring_procedure_templates', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('pouring_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY pouring_procedures_bot_block ON pouring_procedures AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY pouring_procedures_delegated_consent ON pouring_procedures AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY pouring_procedures_bot_read ON pouring_procedures AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('pouring_procedures', 'read'::authz.list_verb)));

CREATE POLICY pouring_procedures_bot_insert ON pouring_procedures AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('pouring_procedures', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('pouring_procedures', 'read'::authz.list_verb)));

CREATE POLICY pouring_procedures_bot_update ON pouring_procedures AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('pouring_procedures', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('pouring_procedures', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('pouring_procedures', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('pouring_procedures', 'read'::authz.list_verb)));

CREATE POLICY pouring_procedures_bot_delete ON pouring_procedures AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('pouring_procedures', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('pouring_procedures', 'read'::authz.list_verb)));

CREATE POLICY procedure_assets_bot_block ON procedure_assets AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY procedure_assets_delegated_consent ON procedure_assets AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY procedure_assets_bot_read ON procedure_assets AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('procedure_assets', 'read'::authz.list_verb)));

CREATE POLICY procedure_assets_bot_insert ON procedure_assets AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('procedure_assets', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('procedure_assets', 'read'::authz.list_verb)));

CREATE POLICY procedure_assets_bot_update ON procedure_assets AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('procedure_assets', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('procedure_assets', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('procedure_assets', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('procedure_assets', 'read'::authz.list_verb)));

CREATE POLICY procedure_assets_bot_delete ON procedure_assets AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('procedure_assets', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('procedure_assets', 'read'::authz.list_verb)));

CREATE POLICY procedure_parameter_values_bot_block ON procedure_parameter_values AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY procedure_parameter_values_delegated_consent ON procedure_parameter_values AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY procedure_parameter_values_bot_read ON procedure_parameter_values AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('procedure_parameter_values', 'read'::authz.list_verb)));

CREATE POLICY procedure_parameter_values_bot_insert ON procedure_parameter_values AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('procedure_parameter_values', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('procedure_parameter_values', 'read'::authz.list_verb)));

CREATE POLICY procedure_parameter_values_bot_update ON procedure_parameter_values AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('procedure_parameter_values', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('procedure_parameter_values', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('procedure_parameter_values', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('procedure_parameter_values', 'read'::authz.list_verb)));

CREATE POLICY procedure_parameter_values_bot_delete ON procedure_parameter_values AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('procedure_parameter_values', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('procedure_parameter_values', 'read'::authz.list_verb)));

CREATE POLICY procedure_statuses_bot_block ON procedure_statuses AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY procedure_statuses_delegated_consent ON procedure_statuses AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY procedure_statuses_bot_read ON procedure_statuses AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('procedure_statuses', 'read'::authz.list_verb)));

CREATE POLICY procedure_statuses_bot_insert ON procedure_statuses AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('procedure_statuses', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('procedure_statuses', 'read'::authz.list_verb)));

CREATE POLICY procedure_statuses_bot_update ON procedure_statuses AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('procedure_statuses', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('procedure_statuses', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('procedure_statuses', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('procedure_statuses', 'read'::authz.list_verb)));

CREATE POLICY procedure_statuses_bot_delete ON procedure_statuses AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('procedure_statuses', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('procedure_statuses', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_parameters_bot_block ON procedure_template_parameters AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY procedure_template_parameters_delegated_consent ON procedure_template_parameters AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY procedure_template_parameters_bot_read ON procedure_template_parameters AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('procedure_template_parameters', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_parameters_bot_insert ON procedure_template_parameters AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('procedure_template_parameters', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('procedure_template_parameters', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_parameters_bot_update ON procedure_template_parameters AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('procedure_template_parameters', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('procedure_template_parameters', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('procedure_template_parameters', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('procedure_template_parameters', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_parameters_bot_delete ON procedure_template_parameters AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('procedure_template_parameters', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('procedure_template_parameters', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_slot_bindings_bot_block ON procedure_template_slot_bindings AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY procedure_template_slot_bindings_delegated_consent ON procedure_template_slot_bindings AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY procedure_template_slot_bindings_bot_read ON procedure_template_slot_bindings AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('procedure_template_slot_bindings', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_slot_bindings_bot_insert ON procedure_template_slot_bindings AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('procedure_template_slot_bindings', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('procedure_template_slot_bindings', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_slot_bindings_bot_update ON procedure_template_slot_bindings AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('procedure_template_slot_bindings', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('procedure_template_slot_bindings', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('procedure_template_slot_bindings', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('procedure_template_slot_bindings', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_slot_bindings_bot_delete ON procedure_template_slot_bindings AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('procedure_template_slot_bindings', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('procedure_template_slot_bindings', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_slots_bot_block ON procedure_template_slots AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY procedure_template_slots_delegated_consent ON procedure_template_slots AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY procedure_template_slots_bot_read ON procedure_template_slots AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('procedure_template_slots', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_slots_bot_insert ON procedure_template_slots AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('procedure_template_slots', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('procedure_template_slots', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_slots_bot_update ON procedure_template_slots AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('procedure_template_slots', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('procedure_template_slots', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('procedure_template_slots', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('procedure_template_slots', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_slots_bot_delete ON procedure_template_slots AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('procedure_template_slots', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('procedure_template_slots', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_states_bot_block ON procedure_template_states AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY procedure_template_states_delegated_consent ON procedure_template_states AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY procedure_template_states_bot_read ON procedure_template_states AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('procedure_template_states', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_states_bot_insert ON procedure_template_states AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('procedure_template_states', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('procedure_template_states', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_states_bot_update ON procedure_template_states AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('procedure_template_states', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('procedure_template_states', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('procedure_template_states', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('procedure_template_states', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_states_bot_delete ON procedure_template_states AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('procedure_template_states', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('procedure_template_states', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_step_edges_bot_block ON procedure_template_step_edges AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY procedure_template_step_edges_delegated_consent ON procedure_template_step_edges AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY procedure_template_step_edges_bot_read ON procedure_template_step_edges AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('procedure_template_step_edges', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_step_edges_bot_insert ON procedure_template_step_edges AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('procedure_template_step_edges', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('procedure_template_step_edges', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_step_edges_bot_update ON procedure_template_step_edges AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('procedure_template_step_edges', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('procedure_template_step_edges', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('procedure_template_step_edges', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('procedure_template_step_edges', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_step_edges_bot_delete ON procedure_template_step_edges AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('procedure_template_step_edges', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('procedure_template_step_edges', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_step_parameters_bot_block ON procedure_template_step_parameters AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY procedure_template_step_parameters_delegated_consent ON procedure_template_step_parameters AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY procedure_template_step_parameters_bot_read ON procedure_template_step_parameters AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('procedure_template_step_parameters', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_step_parameters_bot_insert ON procedure_template_step_parameters AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('procedure_template_step_parameters', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('procedure_template_step_parameters', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_step_parameters_bot_update ON procedure_template_step_parameters AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('procedure_template_step_parameters', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('procedure_template_step_parameters', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('procedure_template_step_parameters', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('procedure_template_step_parameters', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_step_parameters_bot_delete ON procedure_template_step_parameters AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('procedure_template_step_parameters', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('procedure_template_step_parameters', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_steps_bot_block ON procedure_template_steps AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY procedure_template_steps_delegated_consent ON procedure_template_steps AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY procedure_template_steps_bot_read ON procedure_template_steps AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('procedure_template_steps', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_steps_bot_insert ON procedure_template_steps AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('procedure_template_steps', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('procedure_template_steps', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_steps_bot_update ON procedure_template_steps AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('procedure_template_steps', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('procedure_template_steps', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('procedure_template_steps', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('procedure_template_steps', 'read'::authz.list_verb)));

CREATE POLICY procedure_template_steps_bot_delete ON procedure_template_steps AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('procedure_template_steps', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('procedure_template_steps', 'read'::authz.list_verb)));

CREATE POLICY procedure_templates_bot_block ON procedure_templates AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY procedure_templates_delegated_consent ON procedure_templates AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY procedure_templates_bot_read ON procedure_templates AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY procedure_templates_bot_insert ON procedure_templates AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('procedure_templates', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY procedure_templates_bot_update ON procedure_templates AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('procedure_templates', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('procedure_templates', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('procedure_templates', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY procedure_templates_bot_delete ON procedure_templates AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('procedure_templates', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY procedures_bot_block ON procedures AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY procedures_delegated_consent ON procedures AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY procedures_bot_read ON procedures AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('procedures', 'read'::authz.list_verb)));

CREATE POLICY procedures_bot_insert ON procedures AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('procedures', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('procedures', 'read'::authz.list_verb)));

CREATE POLICY procedures_bot_update ON procedures AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('procedures', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('procedures', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('procedures', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('procedures', 'read'::authz.list_verb)));

CREATE POLICY procedures_bot_delete ON procedures AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('procedures', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('procedures', 'read'::authz.list_verb)));

CREATE POLICY quantity_kinds_bot_block ON quantity_kinds AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY quantity_kinds_delegated_consent ON quantity_kinds AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY quantity_kinds_bot_read ON quantity_kinds AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('quantity_kinds', 'read'::authz.list_verb)));

CREATE POLICY quantity_kinds_bot_insert ON quantity_kinds AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('quantity_kinds', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('quantity_kinds', 'read'::authz.list_verb)));

CREATE POLICY quantity_kinds_bot_update ON quantity_kinds AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('quantity_kinds', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('quantity_kinds', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('quantity_kinds', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('quantity_kinds', 'read'::authz.list_verb)));

CREATE POLICY quantity_kinds_bot_delete ON quantity_kinds AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('quantity_kinds', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('quantity_kinds', 'read'::authz.list_verb)));

CREATE POLICY retrieval_procedure_templates_bot_block ON retrieval_procedure_templates AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY retrieval_procedure_templates_delegated_consent ON retrieval_procedure_templates AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY retrieval_procedure_templates_bot_read ON retrieval_procedure_templates AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('retrieval_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY retrieval_procedure_templates_bot_insert ON retrieval_procedure_templates AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('retrieval_procedure_templates', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('retrieval_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY retrieval_procedure_templates_bot_update ON retrieval_procedure_templates AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('retrieval_procedure_templates', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('retrieval_procedure_templates', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('retrieval_procedure_templates', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('retrieval_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY retrieval_procedure_templates_bot_delete ON retrieval_procedure_templates AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('retrieval_procedure_templates', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('retrieval_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY retrieval_procedures_bot_block ON retrieval_procedures AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY retrieval_procedures_delegated_consent ON retrieval_procedures AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY retrieval_procedures_bot_read ON retrieval_procedures AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('retrieval_procedures', 'read'::authz.list_verb)));

CREATE POLICY retrieval_procedures_bot_insert ON retrieval_procedures AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('retrieval_procedures', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('retrieval_procedures', 'read'::authz.list_verb)));

CREATE POLICY retrieval_procedures_bot_update ON retrieval_procedures AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('retrieval_procedures', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('retrieval_procedures', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('retrieval_procedures', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('retrieval_procedures', 'read'::authz.list_verb)));

CREATE POLICY retrieval_procedures_bot_delete ON retrieval_procedures AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('retrieval_procedures', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('retrieval_procedures', 'read'::authz.list_verb)));

CREATE POLICY sample_models_bot_block ON sample_models AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY sample_models_delegated_consent ON sample_models AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY sample_models_bot_read ON sample_models AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('sample_models', 'read'::authz.list_verb)));

CREATE POLICY sample_models_bot_insert ON sample_models AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('sample_models', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('sample_models', 'read'::authz.list_verb)));

CREATE POLICY sample_models_bot_update ON sample_models AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('sample_models', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('sample_models', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('sample_models', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('sample_models', 'read'::authz.list_verb)));

CREATE POLICY sample_models_bot_delete ON sample_models AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('sample_models', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('sample_models', 'read'::authz.list_verb)));

CREATE POLICY sample_source_models_bot_block ON sample_source_models AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY sample_source_models_delegated_consent ON sample_source_models AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY sample_source_models_bot_read ON sample_source_models AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('sample_source_models', 'read'::authz.list_verb)));

CREATE POLICY sample_source_models_bot_insert ON sample_source_models AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('sample_source_models', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('sample_source_models', 'read'::authz.list_verb)));

CREATE POLICY sample_source_models_bot_update ON sample_source_models AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('sample_source_models', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('sample_source_models', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('sample_source_models', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('sample_source_models', 'read'::authz.list_verb)));

CREATE POLICY sample_source_models_bot_delete ON sample_source_models AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('sample_source_models', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('sample_source_models', 'read'::authz.list_verb)));

CREATE POLICY sample_sources_bot_block ON sample_sources AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY sample_sources_delegated_consent ON sample_sources AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY sample_sources_bot_read ON sample_sources AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('sample_sources', 'read'::authz.list_verb)));

CREATE POLICY sample_sources_bot_insert ON sample_sources AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('sample_sources', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('sample_sources', 'read'::authz.list_verb)));

CREATE POLICY sample_sources_bot_update ON sample_sources AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('sample_sources', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('sample_sources', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('sample_sources', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('sample_sources', 'read'::authz.list_verb)));

CREATE POLICY sample_sources_bot_delete ON sample_sources AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('sample_sources', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('sample_sources', 'read'::authz.list_verb)));

CREATE POLICY samples_bot_block ON samples AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY samples_delegated_consent ON samples AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY samples_bot_read ON samples AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('samples', 'read'::authz.list_verb)));

CREATE POLICY samples_bot_insert ON samples AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('samples', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('samples', 'read'::authz.list_verb)));

CREATE POLICY samples_bot_update ON samples AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('samples', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('samples', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('samples', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('samples', 'read'::authz.list_verb)));

CREATE POLICY samples_bot_delete ON samples AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('samples', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('samples', 'read'::authz.list_verb)));

CREATE POLICY slot_role_pairs_bot_block ON slot_role_pairs AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY slot_role_pairs_delegated_consent ON slot_role_pairs AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY slot_role_pairs_bot_read ON slot_role_pairs AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('slot_role_pairs', 'read'::authz.list_verb)));

CREATE POLICY slot_role_pairs_bot_insert ON slot_role_pairs AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('slot_role_pairs', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('slot_role_pairs', 'read'::authz.list_verb)));

CREATE POLICY slot_role_pairs_bot_update ON slot_role_pairs AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('slot_role_pairs', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('slot_role_pairs', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('slot_role_pairs', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('slot_role_pairs', 'read'::authz.list_verb)));

CREATE POLICY slot_role_pairs_bot_delete ON slot_role_pairs AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('slot_role_pairs', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('slot_role_pairs', 'read'::authz.list_verb)));

CREATE POLICY slot_roles_bot_block ON slot_roles AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY slot_roles_delegated_consent ON slot_roles AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY slot_roles_bot_read ON slot_roles AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('slot_roles', 'read'::authz.list_verb)));

CREATE POLICY slot_roles_bot_insert ON slot_roles AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('slot_roles', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('slot_roles', 'read'::authz.list_verb)));

CREATE POLICY slot_roles_bot_update ON slot_roles AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('slot_roles', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('slot_roles', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('slot_roles', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('slot_roles', 'read'::authz.list_verb)));

CREATE POLICY slot_roles_bot_delete ON slot_roles AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('slot_roles', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('slot_roles', 'read'::authz.list_verb)));

CREATE POLICY storage_procedure_templates_bot_block ON storage_procedure_templates AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY storage_procedure_templates_delegated_consent ON storage_procedure_templates AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY storage_procedure_templates_bot_read ON storage_procedure_templates AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('storage_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY storage_procedure_templates_bot_insert ON storage_procedure_templates AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('storage_procedure_templates', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('storage_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY storage_procedure_templates_bot_update ON storage_procedure_templates AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('storage_procedure_templates', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('storage_procedure_templates', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('storage_procedure_templates', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('storage_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY storage_procedure_templates_bot_delete ON storage_procedure_templates AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('storage_procedure_templates', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('storage_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY storage_procedures_bot_block ON storage_procedures AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY storage_procedures_delegated_consent ON storage_procedures AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY storage_procedures_bot_read ON storage_procedures AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('storage_procedures', 'read'::authz.list_verb)));

CREATE POLICY storage_procedures_bot_insert ON storage_procedures AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('storage_procedures', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('storage_procedures', 'read'::authz.list_verb)));

CREATE POLICY storage_procedures_bot_update ON storage_procedures AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('storage_procedures', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('storage_procedures', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('storage_procedures', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('storage_procedures', 'read'::authz.list_verb)));

CREATE POLICY storage_procedures_bot_delete ON storage_procedures AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('storage_procedures', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('storage_procedures', 'read'::authz.list_verb)));

CREATE POLICY supernatant_procedure_templates_bot_block ON supernatant_procedure_templates AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY supernatant_procedure_templates_delegated_consent ON supernatant_procedure_templates AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY supernatant_procedure_templates_bot_read ON supernatant_procedure_templates AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('supernatant_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY supernatant_procedure_templates_bot_insert ON supernatant_procedure_templates AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('supernatant_procedure_templates', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('supernatant_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY supernatant_procedure_templates_bot_update ON supernatant_procedure_templates AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('supernatant_procedure_templates', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('supernatant_procedure_templates', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('supernatant_procedure_templates', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('supernatant_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY supernatant_procedure_templates_bot_delete ON supernatant_procedure_templates AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('supernatant_procedure_templates', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('supernatant_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY supernatant_procedures_bot_block ON supernatant_procedures AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY supernatant_procedures_delegated_consent ON supernatant_procedures AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY supernatant_procedures_bot_read ON supernatant_procedures AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('supernatant_procedures', 'read'::authz.list_verb)));

CREATE POLICY supernatant_procedures_bot_insert ON supernatant_procedures AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('supernatant_procedures', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('supernatant_procedures', 'read'::authz.list_verb)));

CREATE POLICY supernatant_procedures_bot_update ON supernatant_procedures AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('supernatant_procedures', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('supernatant_procedures', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('supernatant_procedures', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('supernatant_procedures', 'read'::authz.list_verb)));

CREATE POLICY supernatant_procedures_bot_delete ON supernatant_procedures AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('supernatant_procedures', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('supernatant_procedures', 'read'::authz.list_verb)));

CREATE POLICY table_name_admitted_parents_bot_block ON table_name_admitted_parents AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY table_name_admitted_parents_delegated_consent ON table_name_admitted_parents AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY table_name_admitted_parents_bot_read ON table_name_admitted_parents AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('table_name_admitted_parents', 'read'::authz.list_verb)));

CREATE POLICY table_name_admitted_parents_bot_insert ON table_name_admitted_parents AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('table_name_admitted_parents', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('table_name_admitted_parents', 'read'::authz.list_verb)));

CREATE POLICY table_name_admitted_parents_bot_update ON table_name_admitted_parents AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('table_name_admitted_parents', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('table_name_admitted_parents', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('table_name_admitted_parents', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('table_name_admitted_parents', 'read'::authz.list_verb)));

CREATE POLICY table_name_admitted_parents_bot_delete ON table_name_admitted_parents AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('table_name_admitted_parents', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('table_name_admitted_parents', 'read'::authz.list_verb)));

CREATE POLICY table_name_ancestors_bot_block ON table_name_ancestors AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY table_name_ancestors_delegated_consent ON table_name_ancestors AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY table_name_ancestors_bot_read ON table_name_ancestors AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('table_name_ancestors', 'read'::authz.list_verb)));

CREATE POLICY table_name_ancestors_bot_insert ON table_name_ancestors AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('table_name_ancestors', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('table_name_ancestors', 'read'::authz.list_verb)));

CREATE POLICY table_name_ancestors_bot_update ON table_name_ancestors AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('table_name_ancestors', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('table_name_ancestors', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('table_name_ancestors', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('table_name_ancestors', 'read'::authz.list_verb)));

CREATE POLICY table_name_ancestors_bot_delete ON table_name_ancestors AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('table_name_ancestors', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('table_name_ancestors', 'read'::authz.list_verb)));

CREATE POLICY table_names_bot_block ON table_names AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY table_names_delegated_consent ON table_names AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY table_names_bot_read ON table_names AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('table_names', 'read'::authz.list_verb)));

CREATE POLICY table_names_bot_insert ON table_names AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('table_names', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('table_names', 'read'::authz.list_verb)));

CREATE POLICY table_names_bot_update ON table_names AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('table_names', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('table_names', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('table_names', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('table_names', 'read'::authz.list_verb)));

CREATE POLICY table_names_bot_delete ON table_names AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('table_names', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('table_names', 'read'::authz.list_verb)));

CREATE POLICY volume_measuring_device_models_bot_block ON volume_measuring_device_models AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY volume_measuring_device_models_delegated_consent ON volume_measuring_device_models AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY volume_measuring_device_models_bot_read ON volume_measuring_device_models AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('volume_measuring_device_models', 'read'::authz.list_verb)));

CREATE POLICY volume_measuring_device_models_bot_insert ON volume_measuring_device_models AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('volume_measuring_device_models', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('volume_measuring_device_models', 'read'::authz.list_verb)));

CREATE POLICY volume_measuring_device_models_bot_update ON volume_measuring_device_models AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('volume_measuring_device_models', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('volume_measuring_device_models', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('volume_measuring_device_models', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('volume_measuring_device_models', 'read'::authz.list_verb)));

CREATE POLICY volume_measuring_device_models_bot_delete ON volume_measuring_device_models AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('volume_measuring_device_models', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('volume_measuring_device_models', 'read'::authz.list_verb)));

CREATE POLICY volume_measuring_devices_bot_block ON volume_measuring_devices AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY volume_measuring_devices_delegated_consent ON volume_measuring_devices AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY volume_measuring_devices_bot_read ON volume_measuring_devices AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('volume_measuring_devices', 'read'::authz.list_verb)));

CREATE POLICY volume_measuring_devices_bot_insert ON volume_measuring_devices AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('volume_measuring_devices', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('volume_measuring_devices', 'read'::authz.list_verb)));

CREATE POLICY volume_measuring_devices_bot_update ON volume_measuring_devices AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('volume_measuring_devices', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('volume_measuring_devices', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('volume_measuring_devices', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('volume_measuring_devices', 'read'::authz.list_verb)));

CREATE POLICY volume_measuring_devices_bot_delete ON volume_measuring_devices AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('volume_measuring_devices', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('volume_measuring_devices', 'read'::authz.list_verb)));

CREATE POLICY volumetric_container_models_bot_block ON volumetric_container_models AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY volumetric_container_models_delegated_consent ON volumetric_container_models AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY volumetric_container_models_bot_read ON volumetric_container_models AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('volumetric_container_models', 'read'::authz.list_verb)));

CREATE POLICY volumetric_container_models_bot_insert ON volumetric_container_models AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('volumetric_container_models', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('volumetric_container_models', 'read'::authz.list_verb)));

CREATE POLICY volumetric_container_models_bot_update ON volumetric_container_models AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('volumetric_container_models', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('volumetric_container_models', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('volumetric_container_models', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('volumetric_container_models', 'read'::authz.list_verb)));

CREATE POLICY volumetric_container_models_bot_delete ON volumetric_container_models AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('volumetric_container_models', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('volumetric_container_models', 'read'::authz.list_verb)));

CREATE POLICY volumetric_containers_bot_block ON volumetric_containers AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY volumetric_containers_delegated_consent ON volumetric_containers AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY volumetric_containers_bot_read ON volumetric_containers AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('volumetric_containers', 'read'::authz.list_verb)));

CREATE POLICY volumetric_containers_bot_insert ON volumetric_containers AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('volumetric_containers', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('volumetric_containers', 'read'::authz.list_verb)));

CREATE POLICY volumetric_containers_bot_update ON volumetric_containers AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('volumetric_containers', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('volumetric_containers', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('volumetric_containers', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('volumetric_containers', 'read'::authz.list_verb)));

CREATE POLICY volumetric_containers_bot_delete ON volumetric_containers AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('volumetric_containers', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('volumetric_containers', 'read'::authz.list_verb)));

CREATE POLICY weighed_container_models_bot_block ON weighed_container_models AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY weighed_container_models_delegated_consent ON weighed_container_models AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY weighed_container_models_bot_read ON weighed_container_models AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('weighed_container_models', 'read'::authz.list_verb)));

CREATE POLICY weighed_container_models_bot_insert ON weighed_container_models AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('weighed_container_models', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('weighed_container_models', 'read'::authz.list_verb)));

CREATE POLICY weighed_container_models_bot_update ON weighed_container_models AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('weighed_container_models', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('weighed_container_models', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('weighed_container_models', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('weighed_container_models', 'read'::authz.list_verb)));

CREATE POLICY weighed_container_models_bot_delete ON weighed_container_models AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('weighed_container_models', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('weighed_container_models', 'read'::authz.list_verb)));

CREATE POLICY weighed_volumetric_container_models_bot_block ON weighed_volumetric_container_models AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY weighed_volumetric_container_models_delegated_consent ON weighed_volumetric_container_models AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY weighed_volumetric_container_models_bot_read ON weighed_volumetric_container_models AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('weighed_volumetric_container_models', 'read'::authz.list_verb)));

CREATE POLICY weighed_volumetric_container_models_bot_insert ON weighed_volumetric_container_models AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('weighed_volumetric_container_models', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('weighed_volumetric_container_models', 'read'::authz.list_verb)));

CREATE POLICY weighed_volumetric_container_models_bot_update ON weighed_volumetric_container_models AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('weighed_volumetric_container_models', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('weighed_volumetric_container_models', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('weighed_volumetric_container_models', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('weighed_volumetric_container_models', 'read'::authz.list_verb)));

CREATE POLICY weighed_volumetric_container_models_bot_delete ON weighed_volumetric_container_models AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('weighed_volumetric_container_models', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('weighed_volumetric_container_models', 'read'::authz.list_verb)));

CREATE POLICY weighing_device_models_bot_block ON weighing_device_models AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY weighing_device_models_delegated_consent ON weighing_device_models AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY weighing_device_models_bot_read ON weighing_device_models AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('weighing_device_models', 'read'::authz.list_verb)));

CREATE POLICY weighing_device_models_bot_insert ON weighing_device_models AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('weighing_device_models', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('weighing_device_models', 'read'::authz.list_verb)));

CREATE POLICY weighing_device_models_bot_update ON weighing_device_models AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('weighing_device_models', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('weighing_device_models', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('weighing_device_models', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('weighing_device_models', 'read'::authz.list_verb)));

CREATE POLICY weighing_device_models_bot_delete ON weighing_device_models AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('weighing_device_models', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('weighing_device_models', 'read'::authz.list_verb)));

CREATE POLICY weighing_devices_bot_block ON weighing_devices AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY weighing_devices_delegated_consent ON weighing_devices AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY weighing_devices_bot_read ON weighing_devices AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('weighing_devices', 'read'::authz.list_verb)));

CREATE POLICY weighing_devices_bot_insert ON weighing_devices AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('weighing_devices', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('weighing_devices', 'read'::authz.list_verb)));

CREATE POLICY weighing_devices_bot_update ON weighing_devices AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('weighing_devices', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('weighing_devices', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('weighing_devices', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('weighing_devices', 'read'::authz.list_verb)));

CREATE POLICY weighing_devices_bot_delete ON weighing_devices AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('weighing_devices', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('weighing_devices', 'read'::authz.list_verb)));

CREATE POLICY weighing_procedure_templates_bot_block ON weighing_procedure_templates AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY weighing_procedure_templates_delegated_consent ON weighing_procedure_templates AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY weighing_procedure_templates_bot_read ON weighing_procedure_templates AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('weighing_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY weighing_procedure_templates_bot_insert ON weighing_procedure_templates AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('weighing_procedure_templates', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('weighing_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY weighing_procedure_templates_bot_update ON weighing_procedure_templates AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('weighing_procedure_templates', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('weighing_procedure_templates', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('weighing_procedure_templates', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('weighing_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY weighing_procedure_templates_bot_delete ON weighing_procedure_templates AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('weighing_procedure_templates', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('weighing_procedure_templates', 'read'::authz.list_verb)));

CREATE POLICY weighing_procedures_bot_block ON weighing_procedures AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY weighing_procedures_delegated_consent ON weighing_procedures AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY weighing_procedures_bot_read ON weighing_procedures AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('weighing_procedures', 'read'::authz.list_verb)));

CREATE POLICY weighing_procedures_bot_insert ON weighing_procedures AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('weighing_procedures', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('weighing_procedures', 'read'::authz.list_verb)));

CREATE POLICY weighing_procedures_bot_update ON weighing_procedures AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('weighing_procedures', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('weighing_procedures', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('weighing_procedures', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('weighing_procedures', 'read'::authz.list_verb)));

CREATE POLICY weighing_procedures_bot_delete ON weighing_procedures AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('weighing_procedures', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('weighing_procedures', 'read'::authz.list_verb)));
