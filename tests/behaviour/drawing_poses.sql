\set ON_ERROR_STOP 1
SET search_path = public, test_tools;
BEGIN;
\ir ../fixture.sql
SELECT plan(35);
RESET ROLE;
-- Requests the record of `sample`, filling the other seven keys with the fixed tools below.
CREATE FUNCTION pg_temp.request_poses(request UUID, sample UUID, organization UUID DEFAULT '20000000-0000-7000-8000-000000000001') RETURNS VOID LANGUAGE sql AS $$
  INSERT INTO public.drawing_pose_requests (namespace_id, id, organization_namespace_id, organization_id,
      ball_model_namespace_id, ball_model_id, centrifuge_model_namespace_id, centrifuge_model_id, dispenser_model_namespace_id, dispenser_model_id,
      mill_model_namespace_id, mill_model_id, rack_model_namespace_id, rack_model_id, sample_model_namespace_id, sample_model_id,
      solvent_model_namespace_id, solvent_model_id, vial_model_namespace_id, vial_model_id)
    SELECT (SELECT authz.caller_namespace()), request, tool.ns, organization,
      tool.ns, 'c7000000-0000-7000-8000-000000000001', tool.ns, 'c7000000-0000-7000-8000-000000000002',
      tool.ns, 'c7000000-0000-7000-8000-000000000003', tool.ns, 'c7000000-0000-7000-8000-000000000004',
      tool.ns, 'c7000000-0000-7000-8000-000000000005', tool.ns, sample,
      tool.ns, 'c7000000-0000-7000-8000-000000000006', tool.ns, 'c7000000-0000-7000-8000-000000000007'
    FROM (VALUES ('30000000-0000-7000-8000-000000000001'::uuid)) AS tool (ns);
$$;
-- Stores a record as the service does.
CREATE FUNCTION pg_temp.store_poses(digest BYTEA, record TEXT) RETURNS VOID LANGUAGE sql AS $$
  INSERT INTO public.drawing_poses (organization_namespace_id, organization_id, inputs_digest, record)
    VALUES ('30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', digest, record);
$$;
GRANT EXECUTE ON FUNCTION pg_temp.request_poses(UUID, UUID, UUID) TO authenticated;
GRANT EXECUTE ON FUNCTION pg_temp.store_poses(BYTEA, TEXT) TO authenticated, pose_service;
GRANT USAGE ON SCHEMA test_tools TO pose_service;
SET ROLE authenticated;
SELECT pg_temp.new_drawing('c8000000-0000-7000-8000-000000000001', 'plant', '<svg id="plant"/>');
SELECT pg_temp.new_drawing('c8000000-0000-7000-8000-000000000002', 'habitat', '<svg id="habitat"/>');
SELECT pg_temp.new_drawing('c8000000-0000-7000-8000-000000000003', 'tool', '<svg id="tool"/>');
SELECT pg_temp.new_drawing('c8000000-0000-7000-8000-000000000004', 'unrelated', '<svg id="unrelated"/>');
SELECT pg_temp.new_model('c7000000-0000-7000-8000-000000000001', 'ball', NULL);
SELECT pg_temp.new_model('c7000000-0000-7000-8000-000000000002', 'centrifuge', NULL);
SELECT pg_temp.new_model('c7000000-0000-7000-8000-000000000003', 'dispenser', NULL);
SELECT pg_temp.new_model('c7000000-0000-7000-8000-000000000004', 'mill', NULL);
SELECT pg_temp.new_model('c7000000-0000-7000-8000-000000000005', 'rack', NULL);
SELECT pg_temp.new_model('c7000000-0000-7000-8000-000000000006', 'solvent', NULL);
SELECT pg_temp.new_model('c7000000-0000-7000-8000-000000000007', 'vial', NULL);
SELECT pg_temp.new_model('c7000000-0000-7000-8000-000000000010', 'plant sample', NULL);
SELECT pg_temp.new_model('c7000000-0000-7000-8000-000000000011', 'leaf sample', 'c7000000-0000-7000-8000-000000000010');
SELECT pg_temp.new_model('c7000000-0000-7000-8000-000000000012', 'unrelated sample', NULL);
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
SELECT pg_temp.show_model(tool.id, 'front', 'c8000000-0000-7000-8000-000000000003') FROM asset_models tool
  WHERE tool.name IN ('ball', 'centrifuge', 'dispenser', 'mill', 'rack', 'solvent', 'vial');
SELECT pg_temp.show_model('c7000000-0000-7000-8000-000000000010', 'front', 'c8000000-0000-7000-8000-000000000001');
SELECT pg_temp.show_model('c7000000-0000-7000-8000-000000000010', 'habitat', 'c8000000-0000-7000-8000-000000000002');
SELECT pg_temp.show_model('c7000000-0000-7000-8000-000000000012', 'front', 'c8000000-0000-7000-8000-000000000004');
UPDATE asset_models SET drawing_part = 'leaf' WHERE id = 'c7000000-0000-7000-8000-000000000011';
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;

SELECT lives_ok($$SELECT pg_temp.request_poses('c9000000-0000-7000-8000-000000000001', 'c7000000-0000-7000-8000-000000000011'); SET CONSTRAINTS ALL IMMEDIATE$$, 'a writer requests the poses of a sample');
SET CONSTRAINTS ALL DEFERRED;
SELECT lives_ok($$SELECT pg_temp.request_poses('c9000000-0000-7000-8000-000000000002', 'c7000000-0000-7000-8000-000000000011'); SET CONSTRAINTS ALL IMMEDIATE$$, 'two requests may name the same models');
SET CONSTRAINTS ALL DEFERRED;
SAVEPOINT requests;
SELECT throws_ok($$SELECT pg_temp.request_poses('c9000000-0000-7000-8000-000000000003', NULL)$$, '42501', NULL, 'a request names a sample');
ROLLBACK TO requests;
SELECT throws_ok($$SELECT pg_temp.request_poses('c9000000-0000-7000-8000-000000000003', 'c7000000-0000-7000-8000-000000000099')$$, '42501', NULL, 'a request names models that exist');
ROLLBACK TO requests;
SELECT throws_ok($$DELETE FROM drawing_pose_requests$$, '42501', NULL, 'a writer deletes no request');
ROLLBACK TO requests;
SELECT throws_ok($$UPDATE drawing_pose_requests SET sample_model_id = 'c7000000-0000-7000-8000-000000000012'$$, '42501', NULL, 'a writer changes no request');
ROLLBACK TO requests;
SELECT throws_ok($$SELECT pg_temp.store_poses(sha256('one'), '{}')$$, '42501', NULL, 'a writer stores no poses');
ROLLBACK TO requests;
SELECT throws_ok($$SELECT * FROM pose_request_drawings('30000000-0000-7000-8000-000000000001', 'c9000000-0000-7000-8000-000000000001')$$, '42501', NULL, 'a writer does not read drawings through a request');
ROLLBACK TO requests;
RELEASE SAVEPOINT requests;

SET ROLE pose_service;
SELECT set_config('app.user_id', '', true);
SELECT is((SELECT count(*) FROM drawing_pose_requests), 2::bigint, 'the service reads the requests');
SELECT results_eq($$SELECT cast_key, view_id, drawing_part, drawing_namespace_id, drawing_id, svg FROM pose_request_drawings('30000000-0000-7000-8000-000000000001', 'c9000000-0000-7000-8000-000000000001') ORDER BY cast_key, view_id$$,
  $$VALUES ('balls'::text, 'front'::text, NULL::text, '30000000-0000-7000-8000-000000000001'::uuid, 'c8000000-0000-7000-8000-000000000003'::uuid, '<svg id="tool"/>'::text),
    ('centrifuge'::text, 'front'::text, NULL::text, '30000000-0000-7000-8000-000000000001'::uuid, 'c8000000-0000-7000-8000-000000000003'::uuid, '<svg id="tool"/>'::text),
    ('dispenser'::text, 'front'::text, NULL::text, '30000000-0000-7000-8000-000000000001'::uuid, 'c8000000-0000-7000-8000-000000000003'::uuid, '<svg id="tool"/>'::text),
    ('mill'::text, 'front'::text, NULL::text, '30000000-0000-7000-8000-000000000001'::uuid, 'c8000000-0000-7000-8000-000000000003'::uuid, '<svg id="tool"/>'::text),
    ('rack'::text, 'front'::text, NULL::text, '30000000-0000-7000-8000-000000000001'::uuid, 'c8000000-0000-7000-8000-000000000003'::uuid, '<svg id="tool"/>'::text),
    ('sample'::text, 'front'::text, 'leaf'::text, '30000000-0000-7000-8000-000000000001'::uuid, 'c8000000-0000-7000-8000-000000000001'::uuid, '<svg id="plant"/>'::text),
    ('sample'::text, 'habitat'::text, 'leaf'::text, '30000000-0000-7000-8000-000000000001'::uuid, 'c8000000-0000-7000-8000-000000000002'::uuid, '<svg id="habitat"/>'::text),
    ('solvent'::text, 'front'::text, NULL::text, '30000000-0000-7000-8000-000000000001'::uuid, 'c8000000-0000-7000-8000-000000000003'::uuid, '<svg id="tool"/>'::text),
    ('vial'::text, 'front'::text, NULL::text, '30000000-0000-7000-8000-000000000001'::uuid, 'c8000000-0000-7000-8000-000000000003'::uuid, '<svg id="tool"/>'::text)$$, 'the service reads every view of the eight models, inherited ones too');
SELECT is_empty($$SELECT * FROM pose_request_drawings('30000000-0000-7000-8000-000000000001', 'c9000000-0000-7000-8000-000000000099')$$, 'without a request the service reads no drawing');
SELECT isnt_empty($$SELECT id, toughness, smallest, uptake_s FROM drawing_materials$$, 'the service reads the materials');
SAVEPOINT service;
SELECT throws_ok($$SELECT 1 FROM drawings$$, '42501', NULL, 'the service reads no drawing directly');
ROLLBACK TO service;
SELECT throws_ok($$SELECT 1 FROM asset_models$$, '42501', NULL, 'the service reads no model');
ROLLBACK TO service;
SELECT throws_ok($$SELECT 1 FROM asset_model_views$$, '42501', NULL, 'the service reads no view directly');
ROLLBACK TO service;
SELECT throws_ok($$SELECT pg_temp.store_poses('\x00', '{}')$$, '23514', NULL, 'a digest holds 32 bytes');
ROLLBACK TO service;
SELECT throws_ok($$SELECT pg_temp.store_poses(sha256('one'), 'dropped')$$, '23514', NULL, 'poses are JSON');
ROLLBACK TO service;
SELECT throws_ok($$SELECT pg_temp.store_poses(sha256('one'), '"' || repeat('é', 32768) || '"')$$, '23514', NULL, 'poses hold at most 64 KiB counted in bytes');
ROLLBACK TO service;
SELECT lives_ok($$SELECT pg_temp.store_poses(sha256('one'), '"' || repeat('a', 65534) || '"')$$, 'poses of exactly 64 KiB are accepted');
ROLLBACK TO service;
RELEASE SAVEPOINT service;
SELECT lives_ok($$SELECT pg_temp.store_poses(sha256('one'), '{"ground": 1}'); SET CONSTRAINTS ALL IMMEDIATE$$, 'the service stores poses');
SET CONSTRAINTS ALL DEFERRED;
SELECT isnt_empty($$SELECT 1 FROM drawing_poses WHERE inputs_digest = sha256('one')$$, 'the service finds a stored digest');
SAVEPOINT stored;
SELECT throws_ok($$SELECT pg_temp.store_poses(sha256('one'), '{}')$$, '23505', NULL, 'an organization holds one record per digest');
ROLLBACK TO stored;
SELECT throws_ok($$SELECT record FROM drawing_poses$$, '42501', NULL, 'the service does not read stored poses back');
ROLLBACK TO stored;
SELECT throws_ok($$UPDATE drawing_poses SET record = '{}'$$, '42501', NULL, 'stored poses never change');
ROLLBACK TO stored;
RELEASE SAVEPOINT stored;
WITH removed AS (DELETE FROM drawing_pose_requests WHERE id = 'c9000000-0000-7000-8000-000000000001' RETURNING id) SELECT is((SELECT count(*) FROM removed), 1::bigint, 'the service deletes an answered request');

SET ROLE authenticated;
SELECT set_config('app.user_id', '10000000-0000-7000-8000-000000000001', true);
SELECT results_eq($$SELECT record FROM drawing_poses WHERE inputs_digest = sha256('one')$$, $$VALUES ('{"ground": 1}'::text)$$, 'a member reads the poses');
SELECT set_config('app.user_id', '10000000-0000-7000-8000-000000000002', true);
SELECT is_empty($$SELECT 1 FROM drawing_poses$$, 'a caller outside the organization reads no poses');
SELECT is_empty($$SELECT 1 FROM drawing_pose_requests$$, 'a caller outside the organization reads no request');
SELECT set_config('app.user_id', '10000000-0000-7000-8000-000000000001', true);
SELECT pg_temp.add_member('20000000-0000-7000-8000-000000000001', '10000000-0000-7000-8000-000000000002');
INSERT INTO user_grants (organization_namespace_id, organization_id, resource_namespace_id, resource_id, resource_kind, user_id, role)
  VALUES ('30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '50000000-0000-7000-8000-000000000001', 'project', '10000000-0000-7000-8000-000000000002', 'reader');
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
SELECT set_config('app.user_id', '10000000-0000-7000-8000-000000000002', true);
SELECT isnt_empty($$SELECT 1 FROM drawing_poses$$, 'a member without write access reads the poses');
SAVEPOINT reader;
SELECT throws_ok($$SELECT pg_temp.request_poses('c9000000-0000-7000-8000-000000000004', 'c7000000-0000-7000-8000-000000000011')$$, '42501', NULL, 'a reader requests no poses');
ROLLBACK TO reader;
RELEASE SAVEPOINT reader;
SELECT set_config('app.user_id', '10000000-0000-7000-8000-000000000001', true);
UPDATE user_grants SET role = 'writer' WHERE user_id = '10000000-0000-7000-8000-000000000002' AND resource_id = '50000000-0000-7000-8000-000000000001';
INSERT INTO resources (namespace_id, id, kind, organization_namespace_id, organization_id, parent_namespace_id, parent_id, parent_kind)
  VALUES ('30000000-0000-7000-8000-000000000001', '50000000-0000-7000-8000-000000000002', 'project', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', 'organization');
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
INSERT INTO resources (namespace_id, id, organization_namespace_id, organization_id, parent_namespace_id, parent_id, created_by_id, kind, parent_kind)
  VALUES ('30000000-0000-7000-8000-000000000001', 'c7000000-0000-7000-8000-000000000013', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '50000000-0000-7000-8000-000000000002', authz.caller_id(), 'ownable', 'project');
INSERT INTO asset_models (namespace_id, id, organization_namespace_id, organization_id, project_namespace_id, project_id, table_name_id, name)
  VALUES ('30000000-0000-7000-8000-000000000001', 'c7000000-0000-7000-8000-000000000013', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '50000000-0000-7000-8000-000000000002', 'asset_models', 'hidden sample');
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
SELECT set_config('app.user_id', '10000000-0000-7000-8000-000000000002', true);
SAVEPOINT project_writer;
SELECT throws_ok($$SELECT pg_temp.request_poses('c9000000-0000-7000-8000-000000000005', 'c7000000-0000-7000-8000-000000000013')$$, '42501', NULL, 'a request names only models its writer reads');
ROLLBACK TO project_writer;
SELECT lives_ok($$SELECT pg_temp.request_poses('c9000000-0000-7000-8000-000000000005', 'c7000000-0000-7000-8000-000000000011'); SET CONSTRAINTS ALL IMMEDIATE$$, 'a writer of one project requests poses');
SET CONSTRAINTS ALL DEFERRED;
RELEASE SAVEPOINT project_writer;
SELECT throws_ok($$SELECT pg_temp.request_poses('c9000000-0000-7000-8000-000000000006', 'c7000000-0000-7000-8000-000000000011', '20000000-0000-7000-8000-000000000009')$$, '42501', NULL, 'a request belongs to an organization its writer writes in');

RESET ROLE;
DELETE FROM resources WHERE id = 'c7000000-0000-7000-8000-000000000011';
SET CONSTRAINTS ALL IMMEDIATE;
SELECT is_empty($$SELECT 1 FROM drawing_pose_requests$$, 'a deleted model takes its requests with it');
SELECT isnt_empty($$SELECT 1 FROM drawing_poses$$, 'stored poses outlive the models they were requested for');
SELECT * FROM finish();
ROLLBACK;
