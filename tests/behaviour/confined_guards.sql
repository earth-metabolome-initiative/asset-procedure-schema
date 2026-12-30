\set ON_ERROR_STOP 1
SET search_path = public, postgis, test_tools;
BEGIN;
\ir ../fixture.sql
SELECT no_plan();
SELECT pg_temp.new_model('a8000000-0000-7000-8000-000000000001', 'ledger item family', NULL, 'physical_asset_models');
SELECT pg_temp.new_model('a8000000-0000-7000-8000-000000000002', 'ledger item', 'a8000000-0000-7000-8000-000000000001', 'physical_asset_models');
SELECT pg_temp.new_model('a8000000-0000-7000-8000-000000000003', 'ledger box', NULL, 'container_models');
SELECT pg_temp.new_model('a8000000-0000-7000-8000-000000000004', 'ledger freezer', NULL, 'container_models');
INSERT INTO physical_asset_models (namespace_id, id, organization_namespace_id, organization_id) SELECT namespace_id, id, organization_namespace_id, organization_id FROM asset_models WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id::text LIKE 'a8%';
INSERT INTO container_models (namespace_id, id, organization_namespace_id, organization_id)
VALUES ('30000000-0000-7000-8000-000000000001', 'a8000000-0000-7000-8000-000000000003', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001'),
  ('30000000-0000-7000-8000-000000000001', 'a8000000-0000-7000-8000-000000000004', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
SELECT pg_temp.create_ownable('88000000-0000-7000-8000-000000000001');
SELECT pg_temp.create_ownable('88000000-0000-7000-8000-000000000002');
INSERT INTO container_compatibility_rules (namespace_id, id, organization_namespace_id, organization_id, project_namespace_id, project_id, table_name_id, container_model_namespace_id, container_model_id, contained_asset_model_namespace_id, contained_asset_model_id, contained_asset_model_organization_namespace_id, contained_asset_model_organization_id, quantity)
VALUES ('30000000-0000-7000-8000-000000000001', '88000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '50000000-0000-7000-8000-000000000001', 'container_compatibility_rules', '30000000-0000-7000-8000-000000000001', 'a8000000-0000-7000-8000-000000000003', '30000000-0000-7000-8000-000000000001', 'a8000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', 1),
  ('30000000-0000-7000-8000-000000000001', '88000000-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '50000000-0000-7000-8000-000000000001', 'container_compatibility_rules', '30000000-0000-7000-8000-000000000001', 'a8000000-0000-7000-8000-000000000004', '30000000-0000-7000-8000-000000000001', 'a8000000-0000-7000-8000-000000000003', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', 1);
SELECT pg_temp.new_template('c8000000-0000-7000-8000-000000000001', 'ledger store');
SELECT pg_temp.new_slot('d8000000-0000-7000-8000-000000000001', 'c8000000-0000-7000-8000-000000000001', 'item', 'a8000000-0000-7000-8000-000000000001', 'input', 1, 1);
SELECT pg_temp.new_slot('d8000000-0000-7000-8000-000000000002', 'c8000000-0000-7000-8000-000000000001', 'box', 'a8000000-0000-7000-8000-000000000003', 'input', 1, 1);
UPDATE procedure_template_slots SET placed_into_slot_namespace_id = '30000000-0000-7000-8000-000000000001', placed_into_slot_id = 'd8000000-0000-7000-8000-000000000002' WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'd8000000-0000-7000-8000-000000000001';
UPDATE procedure_templates SET state_id = 'published' WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'c8000000-0000-7000-8000-000000000001';
SELECT pg_temp.new_template('c8000000-0000-7000-8000-000000000002', 'ledger consume');
SELECT pg_temp.new_slot('d8000000-0000-7000-8000-000000000003', 'c8000000-0000-7000-8000-000000000002', 'consumed', 'a8000000-0000-7000-8000-000000000001', 'consumed', 1, 1);
UPDATE procedure_templates SET state_id = 'published' WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'c8000000-0000-7000-8000-000000000002';
SELECT pg_temp.new_template('c8000000-0000-7000-8000-000000000003', 'ledger freeze');
SELECT pg_temp.new_slot('d8000000-0000-7000-8000-000000000004', 'c8000000-0000-7000-8000-000000000003', 'box', 'a8000000-0000-7000-8000-000000000003', 'input', 1, 1);
SELECT pg_temp.new_slot('d8000000-0000-7000-8000-000000000005', 'c8000000-0000-7000-8000-000000000003', 'freezer', 'a8000000-0000-7000-8000-000000000004', 'input', 1, 1);
UPDATE procedure_template_slots SET placed_into_slot_namespace_id = '30000000-0000-7000-8000-000000000001', placed_into_slot_id = 'd8000000-0000-7000-8000-000000000005' WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'd8000000-0000-7000-8000-000000000004';
UPDATE procedure_templates SET state_id = 'published' WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'c8000000-0000-7000-8000-000000000003';
SELECT pg_temp.new_template('c8000000-0000-7000-8000-000000000011', 'ledger child');
SELECT pg_temp.new_slot('d8000000-0000-7000-8000-000000000011', 'c8000000-0000-7000-8000-000000000011', 'touched', 'a8000000-0000-7000-8000-000000000002', 'input', 0, 1);
UPDATE procedure_templates SET state_id = 'published' WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'c8000000-0000-7000-8000-000000000011';
SELECT pg_temp.new_template('c8000000-0000-7000-8000-000000000010', 'ledger parent');
SELECT pg_temp.new_step('e8000000-0000-7000-8000-000000000001', 'c8000000-0000-7000-8000-000000000010', 'c8000000-0000-7000-8000-000000000011', 'touch', 0);
UPDATE procedure_templates SET state_id = 'published' WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'c8000000-0000-7000-8000-000000000010';
SELECT pg_temp.new_asset('b8000000-0000-7000-8000-000000000001', 'item one', 'a8000000-0000-7000-8000-000000000002', 'physical_assets');
SELECT pg_temp.new_asset('b8000000-0000-7000-8000-000000000002', 'item two', 'a8000000-0000-7000-8000-000000000002', 'physical_assets');
SELECT pg_temp.new_asset('b8000000-0000-7000-8000-000000000003', 'item three', 'a8000000-0000-7000-8000-000000000002', 'physical_assets');
SELECT pg_temp.new_asset('b8000000-0000-7000-8000-000000000010', 'box', 'a8000000-0000-7000-8000-000000000003', 'containers');
SELECT pg_temp.new_asset('b8000000-0000-7000-8000-000000000011', 'freezer', 'a8000000-0000-7000-8000-000000000004', 'containers');
INSERT INTO physical_assets (namespace_id, id, organization_namespace_id, organization_id, physical_asset_model_namespace_id, physical_asset_model_id, physical_asset_model_organization_namespace_id, physical_asset_model_organization_id) SELECT namespace_id, id, organization_namespace_id, organization_id, model_namespace_id, model_id, model_organization_namespace_id, model_organization_id FROM assets WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND namespace_id = '30000000-0000-7000-8000-000000000001' AND id::text LIKE 'b8%';
INSERT INTO containers (namespace_id, id, organization_namespace_id, organization_id, container_model_namespace_id, container_model_id, container_model_organization_namespace_id, container_model_organization_id) SELECT namespace_id, id, organization_namespace_id, organization_id, model_namespace_id, model_id, model_organization_namespace_id, model_organization_id FROM assets WHERE table_name_id = 'containers' AND namespace_id = '30000000-0000-7000-8000-000000000001' AND id::text LIKE 'b8%';
RESET ROLE;
-- Places `contained` into `destination` with the template given, binding them under ids derived from the run.
CREATE FUNCTION pg_temp.place(run UUID, template UUID, contained_slot UUID, destination_slot UUID, contained UUID, destination UUID,
    started TIMESTAMPTZ, ended TIMESTAMPTZ) RETURNS VOID LANGUAGE sql AS $$
SELECT pg_temp.new_procedure(run, template, 'in_progress', NULL, NULL);
UPDATE public.procedures SET started_at = started WHERE namespace_id = pg_temp.ns(run) AND id = run;
SELECT pg_temp.bind(('9' || substring(run::text FROM 2))::uuid, run, contained_slot, contained);
SELECT pg_temp.bind(('8' || substring(run::text FROM 2))::uuid, run, destination_slot, destination);
UPDATE public.procedures SET status_id = 'completed', ended_at = ended WHERE namespace_id = pg_temp.ns(run) AND id = run;
$$;
-- Starts consuming `consumed`, leaving the run in progress.
CREATE FUNCTION pg_temp.consume(run UUID, consumed UUID, started TIMESTAMPTZ) RETURNS VOID LANGUAGE sql AS $$
SELECT pg_temp.new_procedure(run, 'c8000000-0000-7000-8000-000000000002', 'in_progress', NULL, NULL);
UPDATE public.procedures SET started_at = started WHERE namespace_id = pg_temp.ns(run) AND id = run;
SELECT pg_temp.bind(('9' || substring(run::text FROM 2))::uuid, run, 'd8000000-0000-7000-8000-000000000003', consumed);
$$;
GRANT EXECUTE ON FUNCTION pg_temp.place(UUID, UUID, UUID, UUID, UUID, UUID, TIMESTAMPTZ, TIMESTAMPTZ), pg_temp.consume(UUID, UUID, TIMESTAMPTZ),
  pg_temp.act(TEXT) TO authenticated, bot_installation, delegated;
SET ROLE authenticated;
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;

SELECT pg_temp.place('f8000000-0000-7000-8000-000000000005', 'c8000000-0000-7000-8000-000000000003', 'd8000000-0000-7000-8000-000000000004',
  'd8000000-0000-7000-8000-000000000005', 'b8000000-0000-7000-8000-000000000010', 'b8000000-0000-7000-8000-000000000011', '2026-03-01 00:00+00', '2026-03-01 00:30+00');
SELECT pg_temp.place('f8000000-0000-7000-8000-000000000001', 'c8000000-0000-7000-8000-000000000001', 'd8000000-0000-7000-8000-000000000001',
  'd8000000-0000-7000-8000-000000000002', 'b8000000-0000-7000-8000-000000000001', 'b8000000-0000-7000-8000-000000000010', '2026-03-01 01:00+00', '2026-03-01 02:00+00');
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
SELECT ok((SELECT in_use FROM container_compatibility_rules WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = '88000000-0000-7000-8000-000000000001'),
  'a placement marks the rule it counts against as used');
SELECT throws_ok($$UPDATE container_compatibility_rules SET quantity = 2 WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = '88000000-0000-7000-8000-000000000001'$$, '23514',
  'definition 88000000-0000-7000-8000-000000000001 is used, so it is frozen', 'a used rule keeps its quantity');
SELECT throws_ok($$DELETE FROM resources WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = '88000000-0000-7000-8000-000000000001'$$, '23514',
  'definition 88000000-0000-7000-8000-000000000001 is used, so it is frozen', 'a used rule stays');
SELECT throws_ok($$INSERT INTO container_compatibility_rules (namespace_id, id, organization_namespace_id, organization_id, project_namespace_id, project_id, table_name_id, container_model_namespace_id, container_model_id, contained_asset_model_namespace_id, contained_asset_model_id, contained_asset_model_organization_namespace_id, contained_asset_model_organization_id, quantity, in_use)
  VALUES ('30000000-0000-7000-8000-000000000001', '88000000-0000-7000-8000-000000000009', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '50000000-0000-7000-8000-000000000001', 'container_compatibility_rules', '30000000-0000-7000-8000-000000000001', 'a8000000-0000-7000-8000-000000000003', '30000000-0000-7000-8000-000000000001', 'a8000000-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', 1, TRUE)$$, '42501', 'permission denied for table container_compatibility_rules',
  'a client cannot create a rule already marked used');
SELECT throws_ok($$INSERT INTO volumetric_container_models (namespace_id, id, organization_namespace_id, organization_id, volume_l, in_use)
  VALUES ('30000000-0000-7000-8000-000000000001', 'a8000000-0000-7000-8000-000000000003', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', 1.0, TRUE)$$, '42501', 'permission denied for table volumetric_container_models',
  'a client cannot create a volumetric model already marked used');

SELECT pg_temp.consume('f8000000-0000-7000-8000-000000000002', 'b8000000-0000-7000-8000-000000000001', '2026-03-01 03:00+00');
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$UPDATE procedures SET status_id = 'aborted', ended_at = '2026-03-01 03:30+00' WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'f8000000-0000-7000-8000-000000000002'; SET CONSTRAINTS ALL IMMEDIATE$$,
  'aborting a started removal keeps the exit it recorded');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.place('f8000000-0000-7000-8000-000000000003', 'c8000000-0000-7000-8000-000000000001', 'd8000000-0000-7000-8000-000000000001',
  'd8000000-0000-7000-8000-000000000002', 'b8000000-0000-7000-8000-000000000002', 'b8000000-0000-7000-8000-000000000010', '2026-03-01 04:00+00', '2026-03-01 05:00+00'); SET CONSTRAINTS ALL IMMEDIATE$$,
  'the box admits a new item after the aborted removal of its last one');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$DELETE FROM resources WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'f8000000-0000-7000-8000-000000000002'; SET CONSTRAINTS ALL IMMEDIATE$$,
  'an aborted removal may be deleted');
SET CONSTRAINTS ALL DEFERRED;
SELECT pg_temp.consume('f8000000-0000-7000-8000-000000000004', 'b8000000-0000-7000-8000-000000000002', '2026-03-01 05:15+00');
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.place('f8000000-0000-7000-8000-000000000009', 'c8000000-0000-7000-8000-000000000001', 'd8000000-0000-7000-8000-000000000001',
  'd8000000-0000-7000-8000-000000000002', 'b8000000-0000-7000-8000-000000000003', 'b8000000-0000-7000-8000-000000000010', '2026-03-01 05:30+00', '2026-03-01 05:45+00'); SET CONSTRAINTS ALL IMMEDIATE$$,
  'the box admits a third item once the second left, the deleted removal still having taken the first out');
SET CONSTRAINTS ALL DEFERRED;

SELECT throws_ok($$UPDATE procedure_assets SET asset_namespace_id = '30000000-0000-7000-8000-000000000001', asset_id = 'b8000000-0000-7000-8000-000000000003' WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = '98000000-0000-7000-8000-000000000004'$$,
  '23514', 'binding 98000000-0000-7000-8000-000000000004 recorded its asset leaving a container, so its asset cannot change',
  'a started removal cannot rebind the asset it took out');
SELECT throws_ok($$DELETE FROM procedure_assets WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = '98000000-0000-7000-8000-000000000004'$$,
  '23514', 'binding 98000000-0000-7000-8000-000000000004 recorded its asset leaving a container, so its asset cannot change',
  'a started removal cannot unbind the asset it took out');
SELECT throws_ok($$UPDATE procedures SET started_at = '2026-03-01 07:00+00' WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'f8000000-0000-7000-8000-000000000004'$$,
  '23514', 'procedure f8000000-0000-7000-8000-000000000004 recorded an asset leaving a container, so it cannot start later',
  'a started removal cannot move its start later');
SELECT lives_ok($$UPDATE procedures SET started_at = '2026-03-01 05:10+00' WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'f8000000-0000-7000-8000-000000000004'; SET CONSTRAINTS ALL IMMEDIATE$$,
  'a started removal may move its start earlier');
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($$DELETE FROM resources WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'f8000000-0000-7000-8000-000000000004'$$,
  '23514', 'procedure f8000000-0000-7000-8000-000000000004 is in_progress and uses an asset, so it cannot be deleted',
  'a started run using an asset cannot be deleted');

-- A second user, a member of the organization, reads ledgers through the runs and assets shared with them.
SELECT pg_temp.add_member('20000000-0000-7000-8000-000000000001', '10000000-0000-7000-8000-000000000002');
SAVEPOINT shared_reader;
INSERT INTO user_grants (organization_namespace_id, organization_id, resource_namespace_id, resource_id, resource_kind, user_id, role)
VALUES ('30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', 'f8000000-0000-7000-8000-000000000001', 'ownable', '10000000-0000-7000-8000-000000000002', 'reader');
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
SELECT pg_temp.act('10000000-0000-7000-8000-000000000002');
SELECT is((SELECT count(*) FROM asset_uses WHERE asset_namespace_id = '30000000-0000-7000-8000-000000000001' AND asset_id = 'b8000000-0000-7000-8000-000000000001'), 1::bigint,
  'a run reader reads the uses of the assets the run binds');
SELECT is((SELECT count(*) FROM asset_uses WHERE asset_namespace_id = '30000000-0000-7000-8000-000000000001' AND asset_id = 'b8000000-0000-7000-8000-000000000002'), 0::bigint,
  'a run reader reads no uses of other assets');
SELECT is((SELECT count(*) FROM container_occupancies WHERE container_namespace_id = '30000000-0000-7000-8000-000000000001' AND container_id = 'b8000000-0000-7000-8000-000000000010'), 3::bigint,
  'a run reader reads the occupancy of the container the run binds');
SELECT is((SELECT count(*) FROM asset_moves WHERE container_namespace_id = '30000000-0000-7000-8000-000000000001' AND container_id = 'b8000000-0000-7000-8000-000000000010'), 1::bigint,
  'a run reader reads the placements of its own assets into a container and no others');
SELECT results_eq($$SELECT namespace_id, id FROM asset_models WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id::text LIKE 'a8%' ORDER BY id$$,
  $$VALUES ('30000000-0000-7000-8000-000000000001'::uuid, 'a8000000-0000-7000-8000-000000000001'::uuid), ('30000000-0000-7000-8000-000000000001'::uuid, 'a8000000-0000-7000-8000-000000000002'::uuid), ('30000000-0000-7000-8000-000000000001'::uuid, 'a8000000-0000-7000-8000-000000000003'::uuid)$$,
  'a run reader reads the models the run binds and their ancestors');
SELECT results_eq($$SELECT namespace_id, id FROM container_compatibility_rules WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id::text LIKE '88%'$$,
  $$VALUES ('30000000-0000-7000-8000-000000000001'::uuid, '88000000-0000-7000-8000-000000000001'::uuid)$$, 'a run reader reads the rules of the models the run binds');
SELECT pg_temp.act('10000000-0000-7000-8000-000000000001');
ROLLBACK TO shared_reader;

SAVEPOINT enclosure_reader;
INSERT INTO user_grants (organization_namespace_id, organization_id, resource_namespace_id, resource_id, resource_kind, user_id, role)
VALUES ('30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', 'b8000000-0000-7000-8000-000000000001', 'ownable', '10000000-0000-7000-8000-000000000002', 'reader');
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
SELECT pg_temp.act('10000000-0000-7000-8000-000000000002');
SELECT results_eq($$SELECT asset_namespace_id, asset_id, container_namespace_id, container_id FROM asset_moves ORDER BY ended_at$$,
  $$VALUES ('30000000-0000-7000-8000-000000000001'::uuid, 'b8000000-0000-7000-8000-000000000010'::uuid, '30000000-0000-7000-8000-000000000001'::uuid, 'b8000000-0000-7000-8000-000000000011'::uuid),
    ('30000000-0000-7000-8000-000000000001'::uuid, 'b8000000-0000-7000-8000-000000000001'::uuid, '30000000-0000-7000-8000-000000000001'::uuid, 'b8000000-0000-7000-8000-000000000010'::uuid)$$,
  'an asset reader reads the chain of containers around the asset and nothing else inside them');
SELECT pg_temp.act('10000000-0000-7000-8000-000000000001');
ROLLBACK TO enclosure_reader;

SAVEPOINT template_reader;
INSERT INTO user_grants (organization_namespace_id, organization_id, resource_namespace_id, resource_id, resource_kind, user_id, role)
VALUES ('30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', 'c8000000-0000-7000-8000-000000000010', 'ownable', '10000000-0000-7000-8000-000000000002', 'reader');
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
SELECT pg_temp.act('10000000-0000-7000-8000-000000000002');
SELECT results_eq($$SELECT namespace_id, id FROM procedure_templates WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id::text LIKE 'c8%' ORDER BY id$$,
  $$VALUES ('30000000-0000-7000-8000-000000000001'::uuid, 'c8000000-0000-7000-8000-000000000010'::uuid), ('30000000-0000-7000-8000-000000000001'::uuid, 'c8000000-0000-7000-8000-000000000011'::uuid)$$,
  'a template reader reads the templates its steps run');
SELECT results_eq($$SELECT namespace_id, id FROM procedure_template_slots WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id::text LIKE 'd8%'$$,
  $$VALUES ('30000000-0000-7000-8000-000000000001'::uuid, 'd8000000-0000-7000-8000-000000000011'::uuid)$$, 'a template reader reads the slots of the templates its steps run');
SELECT results_eq($$SELECT namespace_id, id FROM asset_models WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id::text LIKE 'a8%' ORDER BY id$$,
  $$VALUES ('30000000-0000-7000-8000-000000000001'::uuid, 'a8000000-0000-7000-8000-000000000001'::uuid), ('30000000-0000-7000-8000-000000000001'::uuid, 'a8000000-0000-7000-8000-000000000002'::uuid)$$,
  'a template reader reads the models its slots name and their ancestors');
SELECT pg_temp.act('10000000-0000-7000-8000-000000000001');
ROLLBACK TO template_reader;

-- Runs freeze for a writer who cannot read their template, here one of another project.
INSERT INTO resources (organization_namespace_id, organization_id, namespace_id, id, kind, parent_namespace_id, parent_id, parent_kind)
  VALUES ('30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '50000000-0000-7000-8000-000000000002', 'project', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', 'organization');
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
INSERT INTO resources (namespace_id, id, organization_namespace_id, organization_id, parent_namespace_id, parent_id, created_by_id, kind, parent_kind)
  VALUES ('30000000-0000-7000-8000-000000000001', 'c8000000-0000-7000-8000-000000000020', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '50000000-0000-7000-8000-000000000002', authz.caller_id(), 'ownable', 'project');
INSERT INTO procedure_templates (namespace_id, id, organization_namespace_id, organization_id, project_namespace_id, project_id, table_name_id, name, first_version_namespace_id, first_version_id, live_namespace_id, live_id)
  VALUES ('30000000-0000-7000-8000-000000000001', 'c8000000-0000-7000-8000-000000000020', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '50000000-0000-7000-8000-000000000002', 'procedure_templates', 'ledger elsewhere', '30000000-0000-7000-8000-000000000001', 'c8000000-0000-7000-8000-000000000020', '30000000-0000-7000-8000-000000000001', 'c8000000-0000-7000-8000-000000000020');
SELECT pg_temp.new_slot('d8000000-0000-7000-8000-000000000020', 'c8000000-0000-7000-8000-000000000020', 'touched',
  'a8000000-0000-7000-8000-000000000002', 'input', 0, 1);
UPDATE procedure_templates SET state_id = 'published' WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'c8000000-0000-7000-8000-000000000020';
SELECT pg_temp.new_procedure('f8000000-0000-7000-8000-000000000007', 'c8000000-0000-7000-8000-000000000020', 'planned', NULL, NULL);
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;

-- A reader of a template reads and runs the whole definition of every template it runs, at any depth.
SAVEPOINT nested_templates;
INSERT INTO resources (namespace_id, id, organization_namespace_id, organization_id, parent_namespace_id, parent_id, created_by_id, kind, parent_kind)
  SELECT '30000000-0000-7000-8000-000000000001', template, '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '50000000-0000-7000-8000-000000000002', authz.caller_id(), 'ownable', 'project'
  FROM unnest(ARRAY['c8000000-0000-7000-8000-000000000040', 'c8000000-0000-7000-8000-000000000041', 'c8000000-0000-7000-8000-000000000042']::uuid[]) template;
INSERT INTO procedure_templates (namespace_id, id, organization_namespace_id, organization_id, project_namespace_id, project_id, table_name_id, name, first_version_namespace_id, first_version_id, live_namespace_id, live_id)
  VALUES ('30000000-0000-7000-8000-000000000001', 'c8000000-0000-7000-8000-000000000040', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '50000000-0000-7000-8000-000000000002', 'procedure_templates', 'ledger innermost', '30000000-0000-7000-8000-000000000001', 'c8000000-0000-7000-8000-000000000040', '30000000-0000-7000-8000-000000000001', 'c8000000-0000-7000-8000-000000000040'),
    ('30000000-0000-7000-8000-000000000001', 'c8000000-0000-7000-8000-000000000041', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '50000000-0000-7000-8000-000000000002', 'procedure_templates', 'ledger middle', '30000000-0000-7000-8000-000000000001', 'c8000000-0000-7000-8000-000000000041', '30000000-0000-7000-8000-000000000001', 'c8000000-0000-7000-8000-000000000041'),
    ('30000000-0000-7000-8000-000000000001', 'c8000000-0000-7000-8000-000000000042', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '50000000-0000-7000-8000-000000000002', 'procedure_templates', 'ledger outermost', '30000000-0000-7000-8000-000000000001', 'c8000000-0000-7000-8000-000000000042', '30000000-0000-7000-8000-000000000001', 'c8000000-0000-7000-8000-000000000042');
SELECT pg_temp.new_slot('d8000000-0000-7000-8000-000000000040', 'c8000000-0000-7000-8000-000000000040', 'touched', 'a8000000-0000-7000-8000-000000000002', 'input', 0, 1);
SELECT pg_temp.new_slot('d8000000-0000-7000-8000-000000000042', 'c8000000-0000-7000-8000-000000000041', 'touched', 'a8000000-0000-7000-8000-000000000002', 'input', 0, 1);
INSERT INTO procedure_template_parameters (namespace_id, id, organization_namespace_id, organization_id, procedure_template_namespace_id, procedure_template_id, name, value_kind_id, quantity_kind_id)
  VALUES ('30000000-0000-7000-8000-000000000001', 'd8000000-0000-7000-8000-000000000041', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', 'c8000000-0000-7000-8000-000000000040', 'inner mass', 'number', 'mass'),
    ('30000000-0000-7000-8000-000000000001', 'd8000000-0000-7000-8000-000000000043', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', 'c8000000-0000-7000-8000-000000000041', 'middle mass', 'number', 'mass');
UPDATE procedure_templates SET state_id = 'published' WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'c8000000-0000-7000-8000-000000000040';
SELECT pg_temp.new_step('e8000000-0000-7000-8000-000000000041', 'c8000000-0000-7000-8000-000000000041', 'c8000000-0000-7000-8000-000000000040', 'first touch', 0);
SELECT pg_temp.new_step('e8000000-0000-7000-8000-000000000042', 'c8000000-0000-7000-8000-000000000041', 'c8000000-0000-7000-8000-000000000040', 'second touch', 1);
SELECT pg_temp.new_edge('e8000000-0000-7000-8000-000000000041', 'e8000000-0000-7000-8000-000000000042');
SELECT pg_temp.new_binding('e8000000-0000-7000-8000-000000000041', 'd8000000-0000-7000-8000-000000000040', 'd8000000-0000-7000-8000-000000000042');
INSERT INTO procedure_template_step_parameters (step_namespace_id, step_id, parameter_namespace_id, parameter_id, parent_template_namespace_id, parent_template_id, child_template_namespace_id, child_template_id, child_template_organization_namespace_id, child_template_organization_id, value_kind_id, organization_namespace_id, organization_id, number_value)
  VALUES ('30000000-0000-7000-8000-000000000001', 'e8000000-0000-7000-8000-000000000041', '30000000-0000-7000-8000-000000000001', 'd8000000-0000-7000-8000-000000000041', '30000000-0000-7000-8000-000000000001', 'c8000000-0000-7000-8000-000000000041', '30000000-0000-7000-8000-000000000001', 'c8000000-0000-7000-8000-000000000040', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', 'number', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', 1.0);
UPDATE procedure_templates SET state_id = 'published' WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'c8000000-0000-7000-8000-000000000041';
SELECT pg_temp.new_step('e8000000-0000-7000-8000-000000000043', 'c8000000-0000-7000-8000-000000000042', 'c8000000-0000-7000-8000-000000000041', 'middle', 0);
UPDATE procedure_templates SET state_id = 'published' WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'c8000000-0000-7000-8000-000000000042';
INSERT INTO user_grants (organization_namespace_id, organization_id, resource_namespace_id, resource_id, resource_kind, user_id, role)
VALUES ('30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '50000000-0000-7000-8000-000000000001', 'project', '10000000-0000-7000-8000-000000000002', 'writer'),
  ('30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', 'c8000000-0000-7000-8000-000000000042', 'ownable', '10000000-0000-7000-8000-000000000002', 'reader');
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
SELECT pg_temp.act('10000000-0000-7000-8000-000000000002');
SELECT results_eq($$SELECT id FROM procedure_template_steps WHERE parent_template_id = 'c8000000-0000-7000-8000-000000000041' ORDER BY id$$,
  $$VALUES ('e8000000-0000-7000-8000-000000000041'::uuid), ('e8000000-0000-7000-8000-000000000042'::uuid)$$,
  'a template reader reads the steps of a template its steps run');
SELECT results_eq($$SELECT predecessor_step_id, successor_step_id FROM procedure_template_step_edges WHERE parent_template_id = 'c8000000-0000-7000-8000-000000000041'$$,
  $$VALUES ('e8000000-0000-7000-8000-000000000041'::uuid, 'e8000000-0000-7000-8000-000000000042'::uuid)$$,
  'a template reader reads the step order of a template its steps run');
SELECT results_eq($$SELECT child_slot_id, parent_slot_id FROM procedure_template_slot_bindings WHERE parent_template_id = 'c8000000-0000-7000-8000-000000000041'$$,
  $$VALUES ('d8000000-0000-7000-8000-000000000040'::uuid, 'd8000000-0000-7000-8000-000000000042'::uuid)$$,
  'a template reader reads the slot bindings of a template its steps run');
SELECT results_eq($$SELECT id FROM procedure_template_parameters WHERE id::text LIKE 'd8%' ORDER BY id$$,
  $$VALUES ('d8000000-0000-7000-8000-000000000041'::uuid), ('d8000000-0000-7000-8000-000000000043'::uuid)$$,
  'a template reader reads the parameters of every template its steps run, at any depth');
SELECT results_eq($$SELECT parameter_id, number_value FROM procedure_template_step_parameters WHERE parent_template_id = 'c8000000-0000-7000-8000-000000000041'$$,
  $$VALUES ('d8000000-0000-7000-8000-000000000041'::uuid, 1.0::double precision)$$,
  'a template reader reads the step parameters of a template its steps run');
SELECT lives_ok($$SELECT pg_temp.new_procedure('f8000000-0000-7000-8000-000000000040', 'c8000000-0000-7000-8000-000000000042', 'planned', NULL, NULL);
  SET CONSTRAINTS ALL IMMEDIATE$$, 'a template reader runs the template');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.new_procedure('f8000000-0000-7000-8000-000000000041', 'c8000000-0000-7000-8000-000000000041', 'planned',
  'f8000000-0000-7000-8000-000000000040', 'e8000000-0000-7000-8000-000000000043'); SET CONSTRAINTS ALL IMMEDIATE$$,
  'a template reader runs a step running a template it reads through the step');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.new_procedure('f8000000-0000-7000-8000-000000000042', 'c8000000-0000-7000-8000-000000000040', 'planned',
  'f8000000-0000-7000-8000-000000000041', 'e8000000-0000-7000-8000-000000000041'); SET CONSTRAINTS ALL IMMEDIATE$$,
  'a template reader runs a step two templates deep');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.bind('98000000-0000-7000-8000-000000000040', 'f8000000-0000-7000-8000-000000000041', 'd8000000-0000-7000-8000-000000000042',
  'b8000000-0000-7000-8000-000000000002'); SET CONSTRAINTS ALL IMMEDIATE$$, 'a template reader binds an asset in a run of a template it reads through a step');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.record_number('f8000000-0000-7000-8000-000000000041', 'd8000000-0000-7000-8000-000000000043', 2.0); SET CONSTRAINTS ALL IMMEDIATE$$,
  'a template reader records a parameter in a run of a template it reads through a step');
SET CONSTRAINTS ALL DEFERRED;
SELECT ok(EXISTS (SELECT 1 FROM procedure_assets WHERE id = '98000000-0000-7000-8000-000000000040')
  AND EXISTS (SELECT 1 FROM procedure_parameter_values WHERE procedure_id = 'f8000000-0000-7000-8000-000000000041'),
  'the run of a template read through a step keeps its binding and its recorded parameter');
SELECT isnt_empty($$UPDATE procedures SET note = 'edited' WHERE id = 'f8000000-0000-7000-8000-000000000042' RETURNING id$$,
  'a template reader changes a run of a template it reads through a step');
SELECT pg_temp.act('10000000-0000-7000-8000-000000000001');
ROLLBACK TO nested_templates;

SAVEPOINT template_access;
INSERT INTO user_grants (organization_namespace_id, organization_id, resource_namespace_id, resource_id, resource_kind, user_id, role)
VALUES ('30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '50000000-0000-7000-8000-000000000001', 'project', '10000000-0000-7000-8000-000000000002', 'writer');
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
SELECT pg_temp.act('10000000-0000-7000-8000-000000000002');
SELECT is_empty($$UPDATE procedures SET note = 'edited' WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'f8000000-0000-7000-8000-000000000007' RETURNING id$$,
  'a run writer who cannot read the template cannot change the run');
SELECT pg_temp.act('10000000-0000-7000-8000-000000000001');
INSERT INTO user_grants (organization_namespace_id, organization_id, resource_namespace_id, resource_id, resource_kind, user_id, role)
VALUES ('30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', 'c8000000-0000-7000-8000-000000000020', 'ownable', '10000000-0000-7000-8000-000000000002', 'reader');
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
SELECT pg_temp.act('10000000-0000-7000-8000-000000000002');
SELECT isnt_empty($$UPDATE procedures SET note = 'edited' WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'f8000000-0000-7000-8000-000000000007' RETURNING id$$,
  'a run writer who reads the template changes the run');
SELECT throws_ok($$UPDATE procedures SET status_id = 'in_progress', started_at = now(), performed_by_id = '10000000-0000-7000-8000-000000000001'
  WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'f8000000-0000-7000-8000-000000000007'$$,
  '23514', 'procedure f8000000-0000-7000-8000-000000000007 names performer 10000000-0000-7000-8000-000000000001, who is not the caller',
  'a run starts only with its caller as performer');
SELECT lives_ok($$UPDATE procedures SET status_id = 'in_progress', started_at = now(), performed_by_id = '10000000-0000-7000-8000-000000000002'
  WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'f8000000-0000-7000-8000-000000000007'; SET CONSTRAINTS ALL IMMEDIATE$$, 'a grant holder outside the organization performs a run');
SET CONSTRAINTS ALL DEFERRED;
SELECT pg_temp.act('10000000-0000-7000-8000-000000000001');
SELECT lives_ok($$UPDATE procedures SET note = 'reviewed' WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'f8000000-0000-7000-8000-000000000007'; SET CONSTRAINTS ALL IMMEDIATE$$,
  'another writer edits a run someone else performs');
SET CONSTRAINTS ALL DEFERRED;
ROLLBACK TO template_access;
SELECT throws_ok($$UPDATE procedures SET performed_by_id = '10000000-0000-7000-8000-000000000002' WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'f8000000-0000-7000-8000-000000000007'$$,
  '23514', 'procedure f8000000-0000-7000-8000-000000000007 names performer 10000000-0000-7000-8000-000000000002, who is not the caller',
  'a writer cannot name someone else as performer');
SELECT throws_ok($$UPDATE procedures SET performed_by_id = '10000000-0000-7000-8000-0000000000ff' WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'f8000000-0000-7000-8000-000000000007'$$,
  '23514', 'procedure f8000000-0000-7000-8000-000000000007 names performer 10000000-0000-7000-8000-0000000000ff, who is not the caller',
  'naming a user who does not exist fails as naming a hidden one does');

-- Resource admin authority permits step-run deletion.
SELECT pg_temp.new_procedure('f8000000-0000-7000-8000-000000000020', 'c8000000-0000-7000-8000-000000000010', 'planned', NULL, NULL);
SELECT pg_temp.new_procedure('f8000000-0000-7000-8000-000000000021', 'c8000000-0000-7000-8000-000000000011', 'planned',
  'f8000000-0000-7000-8000-000000000020', 'e8000000-0000-7000-8000-000000000001');
INSERT INTO user_grants (organization_namespace_id, organization_id, resource_namespace_id, resource_id, resource_kind, user_id, role)
VALUES ('30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', 'f8000000-0000-7000-8000-000000000021', 'ownable', '10000000-0000-7000-8000-000000000002', 'admin');
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
SELECT pg_temp.act('10000000-0000-7000-8000-000000000002');
SAVEPOINT step_run_admin_delete;
SELECT isnt_empty($$DELETE FROM resources WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'f8000000-0000-7000-8000-000000000021' RETURNING id$$,
  'a step run admin deletes the step run without parent reader access');
SET CONSTRAINTS ALL IMMEDIATE;
ROLLBACK TO step_run_admin_delete;
RELEASE SAVEPOINT step_run_admin_delete;
SELECT pg_temp.act('10000000-0000-7000-8000-000000000001');
INSERT INTO user_grants (organization_namespace_id, organization_id, resource_namespace_id, resource_id, resource_kind, user_id, role)
VALUES ('30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', 'f8000000-0000-7000-8000-000000000020', 'ownable', '10000000-0000-7000-8000-000000000002', 'reader');
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
SELECT pg_temp.act('10000000-0000-7000-8000-000000000002');
SELECT isnt_empty($$DELETE FROM resources WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'f8000000-0000-7000-8000-000000000021' RETURNING id$$,
  'a step run admin who reads the parent deletes the step run');
SELECT pg_temp.act('10000000-0000-7000-8000-000000000001');

-- A blocking organization's rows open nothing the caller would otherwise
-- derive from the runs, templates and assets it reads.
INSERT INTO user_grants (organization_namespace_id, organization_id, resource_namespace_id, resource_id, resource_kind, user_id, role)
VALUES ('30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', 'f8000000-0000-7000-8000-000000000005', 'ownable', '10000000-0000-7000-8000-000000000002', 'reader'),
  ('30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', 'c8000000-0000-7000-8000-000000000010', 'ownable', '10000000-0000-7000-8000-000000000002', 'reader'),
  ('30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', 'b8000000-0000-7000-8000-000000000010', 'ownable', '10000000-0000-7000-8000-000000000002', 'reader');
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
SELECT pg_temp.act('10000000-0000-7000-8000-000000000002');
SELECT ok(('30000000-0000-7000-8000-000000000001'::uuid, 'b8000000-0000-7000-8000-000000000011'::uuid) IN (SELECT * FROM ledger_assets()), 'a run reader reads the ledgers of the assets the run binds');
SELECT ok(('30000000-0000-7000-8000-000000000001'::uuid, 'c8000000-0000-7000-8000-000000000011'::uuid) IN (SELECT * FROM readable_templates()), 'a template reader reads the templates its steps run');
SELECT ok(('30000000-0000-7000-8000-000000000001'::uuid, 'a8000000-0000-7000-8000-000000000001'::uuid) IN (SELECT * FROM readable_models()), 'a template reader reads the models its step slots name and their ancestors');
SELECT ok(('30000000-0000-7000-8000-000000000001'::uuid, 'b8000000-0000-7000-8000-000000000011'::uuid) IN (SELECT * FROM enclosing_assets()), 'an asset reader reads the container it was placed into');
SELECT ok(('30000000-0000-7000-8000-000000000001'::uuid, '98000000-0000-7000-8000-000000000005'::uuid) IN (SELECT * FROM enclosing_placements()), 'an asset reader reads the placement that put it into its container');
RESET ROLE;
INSERT INTO user_blocks (organization_namespace_id, organization_id, user_id)
VALUES ('30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '10000000-0000-7000-8000-000000000002');
SET ROLE authenticated;
SELECT ok(('30000000-0000-7000-8000-000000000001'::uuid, 'b8000000-0000-7000-8000-000000000011'::uuid) NOT IN (SELECT * FROM ledger_assets()),
  'a run reader blocked by the run''s organization reads no ledger through its bindings');
SELECT ok(('30000000-0000-7000-8000-000000000001'::uuid, 'c8000000-0000-7000-8000-000000000011'::uuid) NOT IN (SELECT * FROM readable_templates()),
  'a template reader blocked by the template''s organization reads no template through its steps');
SELECT ok(('30000000-0000-7000-8000-000000000001'::uuid, 'a8000000-0000-7000-8000-000000000001'::uuid) NOT IN (SELECT * FROM readable_models()),
  'a reader blocked by the organization naming a model reads no model through its slots, bindings or ancestry');
SELECT ok(('30000000-0000-7000-8000-000000000001'::uuid, 'b8000000-0000-7000-8000-000000000011'::uuid) NOT IN (SELECT * FROM enclosing_assets()),
  'an asset reader blocked by the placing organization reads no container through its placement');
SELECT ok(('30000000-0000-7000-8000-000000000001'::uuid, '98000000-0000-7000-8000-000000000005'::uuid) NOT IN (SELECT * FROM enclosing_placements()),
  'an asset reader blocked by the placing organization reads no placement of its own');

-- A blocking organization's compatibility rules neither admit a holder slot of the caller it blocks nor count what that caller places.
SELECT pg_temp.act('10000000-0000-7000-8000-000000000001');
RESET ROLE;
DELETE FROM user_blocks WHERE organization_namespace_id = '30000000-0000-7000-8000-000000000001' AND organization_id = '20000000-0000-7000-8000-000000000001';
CREATE FUNCTION pg_temp.place_elsewhere(run UUID, item UUID, started TIMESTAMPTZ, ended TIMESTAMPTZ) RETURNS VOID LANGUAGE sql AS $$
INSERT INTO public.procedures (namespace_id, id, organization_namespace_id, organization_id, project_namespace_id, project_id, table_name_id, procedure_template_namespace_id, procedure_template_id, status_id, root_procedure_namespace_id, root_procedure_id, started_at, performed_by_id)
  VALUES ((SELECT authz.caller_namespace()), run, '30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000003', '30000000-0000-7000-8000-000000000002', '50000000-0000-7000-8000-000000000003', 'procedures', '30000000-0000-7000-8000-000000000002', 'c8000000-0000-7000-8000-000000000021', 'in_progress', (SELECT authz.caller_namespace()), run, started, authz.caller_id());
SELECT pg_temp.bind(('9' || substring(run::text FROM 2))::uuid, run, 'd8000000-0000-7000-8000-000000000021', item);
SELECT pg_temp.bind(('8' || substring(run::text FROM 2))::uuid, run, 'd8000000-0000-7000-8000-000000000022', 'b8000000-0000-7000-8000-000000000023');
UPDATE public.procedures SET status_id = 'completed', ended_at = ended WHERE namespace_id = pg_temp.ns(run) AND id = run;
$$;
GRANT EXECUTE ON FUNCTION pg_temp.place_elsewhere(UUID, UUID, TIMESTAMPTZ, TIMESTAMPTZ) TO authenticated, bot_installation, delegated;
SET ROLE authenticated;
INSERT INTO user_grants (organization_namespace_id, organization_id, resource_namespace_id, resource_id, resource_kind, user_id, role)
VALUES ('30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', 'a8000000-0000-7000-8000-000000000001', 'ownable', '10000000-0000-7000-8000-000000000002', 'reader'),
  ('30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', 'a8000000-0000-7000-8000-000000000003', 'ownable', '10000000-0000-7000-8000-000000000002', 'reader');
INSERT INTO user_grants (organization_namespace_id, organization_id, resource_namespace_id, resource_id, resource_kind, user_id, role)
VALUES ('30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', 'c8000000-0000-7000-8000-000000000011', 'ownable', '10000000-0000-7000-8000-000000000002', 'reader');
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
SELECT pg_temp.act('10000000-0000-7000-8000-000000000002');
INSERT INTO organizations (namespace_id, id, created_by_id) VALUES ('30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000003', authz.caller_id());
INSERT INTO resources (namespace_id, id, kind, organization_namespace_id, organization_id) VALUES ('30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000003', 'organization', '30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000003');
INSERT INTO memberships (organization_namespace_id, organization_id, user_id, state) VALUES ('30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000003', authz.caller_id(), 'active');
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
INSERT INTO resources (organization_namespace_id, organization_id, namespace_id, id, kind, parent_namespace_id, parent_id, parent_kind)
VALUES ('30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000003', '30000000-0000-7000-8000-000000000002', '50000000-0000-7000-8000-000000000003', 'project', '30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000003', 'organization');
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
INSERT INTO resources (namespace_id, id, organization_namespace_id, organization_id, parent_namespace_id, parent_id, created_by_id, kind, parent_kind)
SELECT (SELECT authz.caller_namespace()), identifier, '30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000003', '30000000-0000-7000-8000-000000000002', '50000000-0000-7000-8000-000000000003', authz.caller_id(), 'ownable', 'project'
FROM unnest(ARRAY['a8000000-0000-7000-8000-000000000021', 'a8000000-0000-7000-8000-000000000023', 'c8000000-0000-7000-8000-000000000021',
  'c8000000-0000-7000-8000-000000000022', 'b8000000-0000-7000-8000-000000000021', 'b8000000-0000-7000-8000-000000000022',
  'b8000000-0000-7000-8000-000000000023', 'f8000000-0000-7000-8000-000000000031', 'f8000000-0000-7000-8000-000000000032']::uuid[]) identifier;
INSERT INTO asset_models (namespace_id, id, organization_namespace_id, organization_id, project_namespace_id, project_id, table_name_id, name, parent_model_namespace_id, parent_model_id, parent_model_organization_namespace_id, parent_model_organization_id)
VALUES ('30000000-0000-7000-8000-000000000002', 'a8000000-0000-7000-8000-000000000021', '30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000003', '30000000-0000-7000-8000-000000000002', '50000000-0000-7000-8000-000000000003', 'physical_asset_models', 'borrowed item', '30000000-0000-7000-8000-000000000001', 'a8000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001'),
  ('30000000-0000-7000-8000-000000000002', 'a8000000-0000-7000-8000-000000000023', '30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000003', '30000000-0000-7000-8000-000000000002', '50000000-0000-7000-8000-000000000003', 'container_models', 'borrowed box', '30000000-0000-7000-8000-000000000001', 'a8000000-0000-7000-8000-000000000003', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
INSERT INTO physical_asset_models (namespace_id, id, organization_namespace_id, organization_id)
VALUES ('30000000-0000-7000-8000-000000000002', 'a8000000-0000-7000-8000-000000000021', '30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000003'), ('30000000-0000-7000-8000-000000000002', 'a8000000-0000-7000-8000-000000000023', '30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000003');
INSERT INTO container_models (namespace_id, id, organization_namespace_id, organization_id) VALUES ('30000000-0000-7000-8000-000000000002', 'a8000000-0000-7000-8000-000000000023', '30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000003');
INSERT INTO procedure_templates (namespace_id, id, organization_namespace_id, organization_id, project_namespace_id, project_id, table_name_id, name, first_version_namespace_id, first_version_id, live_namespace_id, live_id)
VALUES ('30000000-0000-7000-8000-000000000002', 'c8000000-0000-7000-8000-000000000021', '30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000003', '30000000-0000-7000-8000-000000000002', '50000000-0000-7000-8000-000000000003', 'procedure_templates', 'borrowed store', '30000000-0000-7000-8000-000000000002', 'c8000000-0000-7000-8000-000000000021', '30000000-0000-7000-8000-000000000002', 'c8000000-0000-7000-8000-000000000021'),
  ('30000000-0000-7000-8000-000000000002', 'c8000000-0000-7000-8000-000000000022', '30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000003', '30000000-0000-7000-8000-000000000002', '50000000-0000-7000-8000-000000000003', 'procedure_templates', 'borrowed restore', '30000000-0000-7000-8000-000000000002', 'c8000000-0000-7000-8000-000000000022', '30000000-0000-7000-8000-000000000002', 'c8000000-0000-7000-8000-000000000022');
INSERT INTO procedure_template_slots (namespace_id, id, organization_namespace_id, organization_id, procedure_template_namespace_id, procedure_template_id, name, asset_model_namespace_id, asset_model_id, asset_model_organization_namespace_id, asset_model_organization_id, role_id, minimum_count, maximum_count)
VALUES ('30000000-0000-7000-8000-000000000002', 'd8000000-0000-7000-8000-000000000021', '30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000003', '30000000-0000-7000-8000-000000000002', 'c8000000-0000-7000-8000-000000000021', 'item', '30000000-0000-7000-8000-000000000002', 'a8000000-0000-7000-8000-000000000021', '30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000003', 'input', 1, 1),
  ('30000000-0000-7000-8000-000000000002', 'd8000000-0000-7000-8000-000000000022', '30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000003', '30000000-0000-7000-8000-000000000002', 'c8000000-0000-7000-8000-000000000021', 'box', '30000000-0000-7000-8000-000000000002', 'a8000000-0000-7000-8000-000000000023', '30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000003', 'input', 1, 1),
  ('30000000-0000-7000-8000-000000000002', 'd8000000-0000-7000-8000-000000000023', '30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000003', '30000000-0000-7000-8000-000000000002', 'c8000000-0000-7000-8000-000000000022', 'item', '30000000-0000-7000-8000-000000000002', 'a8000000-0000-7000-8000-000000000021', '30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000003', 'input', 1, 1),
  ('30000000-0000-7000-8000-000000000002', 'd8000000-0000-7000-8000-000000000024', '30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000003', '30000000-0000-7000-8000-000000000002', 'c8000000-0000-7000-8000-000000000022', 'box', '30000000-0000-7000-8000-000000000002', 'a8000000-0000-7000-8000-000000000023', '30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000003', 'input', 1, 1);
SELECT lives_ok($$UPDATE procedure_template_slots SET placed_into_slot_namespace_id = '30000000-0000-7000-8000-000000000002', placed_into_slot_id = 'd8000000-0000-7000-8000-000000000022'
  WHERE namespace_id = '30000000-0000-7000-8000-000000000002' AND id = 'd8000000-0000-7000-8000-000000000021'; SET CONSTRAINTS ALL IMMEDIATE$$,
  'a rule of another organization admits a holder slot through the models it names');
SET CONSTRAINTS ALL DEFERRED;
UPDATE procedure_templates SET state_id = 'published' WHERE namespace_id = '30000000-0000-7000-8000-000000000002' AND id = 'c8000000-0000-7000-8000-000000000021';
INSERT INTO assets (namespace_id, id, organization_namespace_id, organization_id, project_namespace_id, project_id, table_name_id, model_namespace_id, model_id, model_organization_namespace_id, model_organization_id, name)
VALUES ('30000000-0000-7000-8000-000000000002', 'b8000000-0000-7000-8000-000000000021', '30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000003', '30000000-0000-7000-8000-000000000002', '50000000-0000-7000-8000-000000000003', 'physical_assets', '30000000-0000-7000-8000-000000000002', 'a8000000-0000-7000-8000-000000000021', '30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000003', 'borrowed item one'),
  ('30000000-0000-7000-8000-000000000002', 'b8000000-0000-7000-8000-000000000022', '30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000003', '30000000-0000-7000-8000-000000000002', '50000000-0000-7000-8000-000000000003', 'physical_assets', '30000000-0000-7000-8000-000000000002', 'a8000000-0000-7000-8000-000000000021', '30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000003', 'borrowed item two'),
  ('30000000-0000-7000-8000-000000000002', 'b8000000-0000-7000-8000-000000000023', '30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000003', '30000000-0000-7000-8000-000000000002', '50000000-0000-7000-8000-000000000003', 'containers', '30000000-0000-7000-8000-000000000002', 'a8000000-0000-7000-8000-000000000023', '30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000003', 'borrowed box');
INSERT INTO physical_assets (namespace_id, id, organization_namespace_id, organization_id, physical_asset_model_namespace_id, physical_asset_model_id, physical_asset_model_organization_namespace_id, physical_asset_model_organization_id)
SELECT namespace_id, id, organization_namespace_id, organization_id, model_namespace_id, model_id, model_organization_namespace_id, model_organization_id FROM assets WHERE organization_namespace_id = '30000000-0000-7000-8000-000000000002' AND organization_id = '20000000-0000-7000-8000-000000000003';
INSERT INTO containers (namespace_id, id, organization_namespace_id, organization_id, container_model_namespace_id, container_model_id, container_model_organization_namespace_id, container_model_organization_id)
VALUES ('30000000-0000-7000-8000-000000000002', 'b8000000-0000-7000-8000-000000000023', '30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000003', '30000000-0000-7000-8000-000000000002', 'a8000000-0000-7000-8000-000000000023', '30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000003');
SELECT pg_temp.place_elsewhere('f8000000-0000-7000-8000-000000000031', 'b8000000-0000-7000-8000-000000000021', '2026-04-01 00:00+00', '2026-04-01 01:00+00');
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
INSERT INTO resources (namespace_id, id, organization_namespace_id, organization_id, parent_namespace_id, parent_id, created_by_id, kind, parent_kind)
SELECT (SELECT authz.caller_namespace()), identifier, '30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000003', '30000000-0000-7000-8000-000000000002', '50000000-0000-7000-8000-000000000003', authz.caller_id(), 'ownable', 'project'
FROM unnest(ARRAY['c8000000-0000-7000-8000-000000000025', 'f8000000-0000-7000-8000-000000000033', 'f8000000-0000-7000-8000-000000000034', 'f8000000-0000-7000-8000-000000000035', 'f8000000-0000-7000-8000-000000000036']::uuid[]) identifier;
INSERT INTO procedure_templates (namespace_id, id, organization_namespace_id, organization_id, project_namespace_id, project_id, table_name_id, name, first_version_namespace_id, first_version_id, live_namespace_id, live_id)
VALUES ((SELECT authz.caller_namespace()), 'c8000000-0000-7000-8000-000000000025', '30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000003', '30000000-0000-7000-8000-000000000002', '50000000-0000-7000-8000-000000000003', 'procedure_templates', 'borrowed parent', (SELECT authz.caller_namespace()), 'c8000000-0000-7000-8000-000000000025', (SELECT authz.caller_namespace()), 'c8000000-0000-7000-8000-000000000025');
INSERT INTO procedure_template_steps (namespace_id, id, organization_namespace_id, organization_id, parent_template_namespace_id, parent_template_id, name, position)
VALUES ((SELECT authz.caller_namespace()), 'e8000000-0000-7000-8000-000000000025', '30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000003', pg_temp.ns('c8000000-0000-7000-8000-000000000025'), 'c8000000-0000-7000-8000-000000000025', 'borrowed touch', 0);
INSERT INTO procedure_template_step_alternatives (step_namespace_id, step_id, parent_template_namespace_id, parent_template_id, child_template_namespace_id, child_template_id, child_template_organization_namespace_id, child_template_organization_id, organization_namespace_id, organization_id, position)
VALUES ((SELECT authz.caller_namespace()), 'e8000000-0000-7000-8000-000000000025', pg_temp.ns('c8000000-0000-7000-8000-000000000025'), 'c8000000-0000-7000-8000-000000000025', '30000000-0000-7000-8000-000000000001', 'c8000000-0000-7000-8000-000000000011', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000003', 0);
UPDATE procedure_templates SET state_id = 'published' WHERE id = 'c8000000-0000-7000-8000-000000000025';
-- Runs the borrowed step of 'c8000000-0000-7000-8000-000000000025' under the run `parent` of it.
CREATE FUNCTION pg_temp.run_borrowed_step(run UUID, parent UUID) RETURNS VOID LANGUAGE sql AS $$
INSERT INTO public.procedures (namespace_id, id, organization_namespace_id, organization_id, project_namespace_id, project_id, table_name_id, procedure_template_namespace_id, procedure_template_id, status_id,
    parent_procedure_namespace_id, parent_procedure_id, parent_template_namespace_id, parent_template_id, step_namespace_id, step_id, root_procedure_namespace_id, root_procedure_id)
  VALUES ((SELECT authz.caller_namespace()), run, '30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000003', '30000000-0000-7000-8000-000000000002', '50000000-0000-7000-8000-000000000003', 'procedures',
    '30000000-0000-7000-8000-000000000001', 'c8000000-0000-7000-8000-000000000011', 'planned', pg_temp.ns(parent), parent,
    pg_temp.ns('c8000000-0000-7000-8000-000000000025'), 'c8000000-0000-7000-8000-000000000025', pg_temp.ns('e8000000-0000-7000-8000-000000000025'), 'e8000000-0000-7000-8000-000000000025',
    pg_temp.ns(parent), parent);
$$;
INSERT INTO procedures (namespace_id, id, organization_namespace_id, organization_id, project_namespace_id, project_id, table_name_id, procedure_template_namespace_id, procedure_template_id, status_id, root_procedure_namespace_id, root_procedure_id)
SELECT (SELECT authz.caller_namespace()), run, '30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000003', '30000000-0000-7000-8000-000000000002', '50000000-0000-7000-8000-000000000003', 'procedures',
  pg_temp.ns('c8000000-0000-7000-8000-000000000025'), 'c8000000-0000-7000-8000-000000000025', 'planned', (SELECT authz.caller_namespace()), run
FROM unnest(ARRAY['f8000000-0000-7000-8000-000000000033', 'f8000000-0000-7000-8000-000000000036']::uuid[]) run;
SELECT lives_ok($$SELECT pg_temp.run_borrowed_step('f8000000-0000-7000-8000-000000000034', 'f8000000-0000-7000-8000-000000000033'); SET CONSTRAINTS ALL IMMEDIATE$$,
  'a step of one organization''s template runs a template of another organization');
SET CONSTRAINTS ALL DEFERRED;
RESET ROLE;
SELECT isnt_empty($$SELECT 1 FROM container_occupancies
  WHERE contained_binding_namespace_id = '30000000-0000-7000-8000-000000000002' AND contained_binding_id = '98000000-0000-7000-8000-000000000031' AND rule_namespace_id = '30000000-0000-7000-8000-000000000001' AND rule_id = '88000000-0000-7000-8000-000000000001'$$,
  'a placement counts against the rule of another organization admitting it');
INSERT INTO user_blocks (organization_namespace_id, organization_id, user_id)
VALUES ('30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '10000000-0000-7000-8000-000000000002');
SET ROLE authenticated;
SELECT is_empty($$SELECT 1 FROM procedure_templates WHERE id = 'c8000000-0000-7000-8000-000000000011'$$,
  'a reader blocked by a template''s organization reads it through no step of another organization');
SELECT throws_ok($$SELECT pg_temp.run_borrowed_step('f8000000-0000-7000-8000-000000000035', 'f8000000-0000-7000-8000-000000000036')$$, '42501',
  'new row violates row-level security policy for table "procedures"',
  'a caller blocked by a template''s organization runs it through no step of another organization');
SELECT lives_ok($$SELECT pg_temp.place_elsewhere('f8000000-0000-7000-8000-000000000032', 'b8000000-0000-7000-8000-000000000022',
  '2026-04-01 02:00+00', '2026-04-01 03:00+00'); SET CONSTRAINTS ALL IMMEDIATE$$,
  'a blocking organization''s rule does not cap a container of the caller it blocks');
SET CONSTRAINTS ALL DEFERRED;
RESET ROLE;
SELECT is_empty($$SELECT 1 FROM container_occupancies WHERE contained_binding_namespace_id = '30000000-0000-7000-8000-000000000002' AND contained_binding_id = '98000000-0000-7000-8000-000000000032'$$,
  'a placement by a blocked caller counts against no rule of the blocking organization');
SET ROLE authenticated;
SELECT throws_ok($$UPDATE procedure_template_slots SET placed_into_slot_namespace_id = '30000000-0000-7000-8000-000000000002', placed_into_slot_id = 'd8000000-0000-7000-8000-000000000024'
  WHERE namespace_id = '30000000-0000-7000-8000-000000000002' AND id = 'd8000000-0000-7000-8000-000000000023'; SET CONSTRAINTS ALL IMMEDIATE$$,
  '23503', 'holder slot requires compatible models', 'a blocking organization''s rule admits no holder slot of the caller it blocks');
SET CONSTRAINTS ALL DEFERRED;

-- A block cuts what the blocking organization's template opens, even a template of a third organization.
RESET ROLE;
DELETE FROM user_blocks WHERE organization_namespace_id = '30000000-0000-7000-8000-000000000001' AND organization_id = '20000000-0000-7000-8000-000000000001';
INSERT INTO users (id, owned_namespace_id) VALUES ('10000000-0000-7000-8000-000000000003', '30000000-0000-7000-8000-000000000003');
SET ROLE authenticated;
SELECT pg_temp.act('10000000-0000-7000-8000-000000000003');
INSERT INTO organizations (namespace_id, id, created_by_id) VALUES ('30000000-0000-7000-8000-000000000003', '20000000-0000-7000-8000-000000000004', authz.caller_id());
INSERT INTO resources (namespace_id, id, kind, organization_namespace_id, organization_id) VALUES ('30000000-0000-7000-8000-000000000003', '20000000-0000-7000-8000-000000000004', 'organization', '30000000-0000-7000-8000-000000000003', '20000000-0000-7000-8000-000000000004');
INSERT INTO memberships (organization_namespace_id, organization_id, user_id, state) VALUES ('30000000-0000-7000-8000-000000000003', '20000000-0000-7000-8000-000000000004', authz.caller_id(), 'active');
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
INSERT INTO resources (organization_namespace_id, organization_id, namespace_id, id, kind, parent_namespace_id, parent_id, parent_kind)
VALUES ('30000000-0000-7000-8000-000000000003', '20000000-0000-7000-8000-000000000004', '30000000-0000-7000-8000-000000000003', '50000000-0000-7000-8000-000000000004', 'project', '30000000-0000-7000-8000-000000000003', '20000000-0000-7000-8000-000000000004', 'organization');
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
INSERT INTO resources (namespace_id, id, organization_namespace_id, organization_id, parent_namespace_id, parent_id, created_by_id, kind, parent_kind)
VALUES ('30000000-0000-7000-8000-000000000003', 'c8000000-0000-7000-8000-000000000026', '30000000-0000-7000-8000-000000000003', '20000000-0000-7000-8000-000000000004', '30000000-0000-7000-8000-000000000003', '50000000-0000-7000-8000-000000000004', authz.caller_id(), 'ownable', 'project');
INSERT INTO procedure_templates (namespace_id, id, organization_namespace_id, organization_id, project_namespace_id, project_id, table_name_id, name, first_version_namespace_id, first_version_id, live_namespace_id, live_id)
VALUES ('30000000-0000-7000-8000-000000000003', 'c8000000-0000-7000-8000-000000000026', '30000000-0000-7000-8000-000000000003', '20000000-0000-7000-8000-000000000004', '30000000-0000-7000-8000-000000000003', '50000000-0000-7000-8000-000000000004', 'procedure_templates', 'outside leaf', '30000000-0000-7000-8000-000000000003', 'c8000000-0000-7000-8000-000000000026', '30000000-0000-7000-8000-000000000003', 'c8000000-0000-7000-8000-000000000026');
INSERT INTO procedure_template_parameters (namespace_id, id, organization_namespace_id, organization_id, procedure_template_namespace_id, procedure_template_id, name, value_kind_id)
VALUES ('30000000-0000-7000-8000-000000000003', '7a000000-0000-7000-8000-000000000026', '30000000-0000-7000-8000-000000000003', '20000000-0000-7000-8000-000000000004', '30000000-0000-7000-8000-000000000003', 'c8000000-0000-7000-8000-000000000026', 'note', 'text');
UPDATE procedure_templates SET state_id = 'published' WHERE namespace_id = '30000000-0000-7000-8000-000000000003' AND id = 'c8000000-0000-7000-8000-000000000026';
SELECT pg_temp.add_member('20000000-0000-7000-8000-000000000004', '10000000-0000-7000-8000-000000000001');
SELECT pg_temp.act('10000000-0000-7000-8000-000000000003');
INSERT INTO user_grants (organization_namespace_id, organization_id, resource_namespace_id, resource_id, resource_kind, user_id, role)
VALUES ('30000000-0000-7000-8000-000000000003', '20000000-0000-7000-8000-000000000004', '30000000-0000-7000-8000-000000000003', 'c8000000-0000-7000-8000-000000000026', 'ownable', '10000000-0000-7000-8000-000000000001', 'reader');
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
SELECT pg_temp.act('10000000-0000-7000-8000-000000000001');
SELECT pg_temp.new_template('c8000000-0000-7000-8000-000000000027', 'blocking middle');
SELECT pg_temp.new_step('e8000000-0000-7000-8000-000000000027', 'c8000000-0000-7000-8000-000000000027', 'c8000000-0000-7000-8000-000000000026', 'outside', 0);
UPDATE procedure_templates SET state_id = 'published' WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = 'c8000000-0000-7000-8000-000000000027';
INSERT INTO user_grants (organization_namespace_id, organization_id, resource_namespace_id, resource_id, resource_kind, user_id, role)
VALUES ('30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', 'c8000000-0000-7000-8000-000000000027', 'ownable', '10000000-0000-7000-8000-000000000002', 'reader');
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
SELECT pg_temp.act('10000000-0000-7000-8000-000000000002');
INSERT INTO resources (namespace_id, id, organization_namespace_id, organization_id, parent_namespace_id, parent_id, created_by_id, kind, parent_kind)
VALUES ((SELECT authz.caller_namespace()), 'c8000000-0000-7000-8000-000000000028', '30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000003', '30000000-0000-7000-8000-000000000002', '50000000-0000-7000-8000-000000000003', authz.caller_id(), 'ownable', 'project');
INSERT INTO procedure_templates (namespace_id, id, organization_namespace_id, organization_id, project_namespace_id, project_id, table_name_id, name, first_version_namespace_id, first_version_id, live_namespace_id, live_id)
VALUES ((SELECT authz.caller_namespace()), 'c8000000-0000-7000-8000-000000000028', '30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000003', '30000000-0000-7000-8000-000000000002', '50000000-0000-7000-8000-000000000003', 'procedure_templates', 'outer', (SELECT authz.caller_namespace()), 'c8000000-0000-7000-8000-000000000028', (SELECT authz.caller_namespace()), 'c8000000-0000-7000-8000-000000000028');
INSERT INTO procedure_template_steps (namespace_id, id, organization_namespace_id, organization_id, parent_template_namespace_id, parent_template_id, name, position)
VALUES ((SELECT authz.caller_namespace()), 'e8000000-0000-7000-8000-000000000028', '30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000003', (SELECT authz.caller_namespace()), 'c8000000-0000-7000-8000-000000000028', 'middle', 0);
INSERT INTO procedure_template_step_alternatives (step_namespace_id, step_id, parent_template_namespace_id, parent_template_id, child_template_namespace_id, child_template_id, child_template_organization_namespace_id, child_template_organization_id, organization_namespace_id, organization_id, position)
VALUES ((SELECT authz.caller_namespace()), 'e8000000-0000-7000-8000-000000000028', (SELECT authz.caller_namespace()), 'c8000000-0000-7000-8000-000000000028', '30000000-0000-7000-8000-000000000001', 'c8000000-0000-7000-8000-000000000027', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000002', '20000000-0000-7000-8000-000000000003', 0);
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
RESET ROLE;
INSERT INTO user_blocks (organization_namespace_id, organization_id, user_id)
VALUES ('30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '10000000-0000-7000-8000-000000000002');
SET ROLE authenticated;
SELECT is_empty($$SELECT 1 FROM procedure_templates WHERE id = 'c8000000-0000-7000-8000-000000000027'$$,
  'a blocked reader reads no template of the blocking organization its own template runs');
SELECT is_empty($$SELECT 1 FROM procedure_template_steps WHERE id = 'e8000000-0000-7000-8000-000000000027'$$,
  'a blocked reader reads no step of the blocking organization''s template');
SELECT is_empty($$SELECT 1 FROM procedure_templates WHERE id = 'c8000000-0000-7000-8000-000000000026'$$,
  'a blocked reader reads no template of a third organization through a blocking organization''s template');
SELECT pg_temp.act('10000000-0000-7000-8000-000000000001');
SELECT * FROM finish();
ROLLBACK;
