\set ON_ERROR_STOP 1
SET search_path = public, postgis, test_tools;
BEGIN;
\ir ../fixture.sql
SELECT plan(15);
-- PostgreSQL 18 reports a refused `ON DELETE RESTRICT` with its own SQLSTATE, 23001, where 17 reports 23503.
SELECT CASE WHEN current_setting('server_version_num')::INTEGER >= 180000 THEN '23001' ELSE '23503' END AS restrict_violation \gset
SELECT pg_temp.create_ownable('61000000-0000-7000-8000-000000000001');
INSERT INTO brands (namespace_id, id, organization_namespace_id, organization_id, project_namespace_id, project_id, table_name_id, name)
VALUES ('30000000-0000-7000-8000-000000000001', '61000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001',
        '30000000-0000-7000-8000-000000000001', '50000000-0000-7000-8000-000000000001', 'brands', 'Cascade test brand');
SELECT pg_temp.new_model('62000001-0000-7000-8000-000000000001', 'weighing_device base', NULL, 'weighing_device_models');
INSERT INTO physical_asset_models (namespace_id, id, organization_namespace_id, organization_id)
VALUES ('30000000-0000-7000-8000-000000000001', '62000001-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
INSERT INTO weighing_device_models (namespace_id, id, organization_namespace_id, organization_id)
VALUES ('30000000-0000-7000-8000-000000000001', '62000001-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
SELECT pg_temp.new_model('62000001-0000-7000-8000-000000000002', 'weighing_device commercial', '62000001-0000-7000-8000-000000000001', 'commercial_weighing_device_models');
INSERT INTO physical_asset_models (namespace_id, id, organization_namespace_id, organization_id)
VALUES ('30000000-0000-7000-8000-000000000001', '62000001-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
INSERT INTO weighing_device_models (namespace_id, id, organization_namespace_id, organization_id)
VALUES ('30000000-0000-7000-8000-000000000001', '62000001-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
INSERT INTO commercial_products (namespace_id, id, organization_namespace_id, organization_id, brand_namespace_id, brand_id, brand_organization_namespace_id, brand_organization_id)
VALUES ('30000000-0000-7000-8000-000000000001', '62000001-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '61000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
INSERT INTO commercial_weighing_device_models (namespace_id, id, organization_namespace_id, organization_id, weighing_device_model_namespace_id, weighing_device_model_id, weighing_device_model_organization_namespace_id, weighing_device_model_organization_id)
VALUES ('30000000-0000-7000-8000-000000000001', '62000001-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '62000001-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($statement$DELETE FROM resources WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = '62000001-0000-7000-8000-000000000001'; SET CONSTRAINTS ALL IMMEDIATE$statement$, '23503', NULL, 'weighing_device base model deletion preserves independent commercial model');
SELECT pg_temp.new_model('62000002-0000-7000-8000-000000000001', 'volume_measuring_device base', NULL, 'volume_measuring_device_models');
INSERT INTO physical_asset_models (namespace_id, id, organization_namespace_id, organization_id)
VALUES ('30000000-0000-7000-8000-000000000001', '62000002-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
INSERT INTO volume_measuring_device_models (namespace_id, id, organization_namespace_id, organization_id)
VALUES ('30000000-0000-7000-8000-000000000001', '62000002-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
SELECT pg_temp.new_model('62000002-0000-7000-8000-000000000002', 'volume_measuring_device commercial', '62000002-0000-7000-8000-000000000001', 'commercial_volume_measuring_device_models');
INSERT INTO physical_asset_models (namespace_id, id, organization_namespace_id, organization_id)
VALUES ('30000000-0000-7000-8000-000000000001', '62000002-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
INSERT INTO volume_measuring_device_models (namespace_id, id, organization_namespace_id, organization_id)
VALUES ('30000000-0000-7000-8000-000000000001', '62000002-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
INSERT INTO commercial_products (namespace_id, id, organization_namespace_id, organization_id, brand_namespace_id, brand_id, brand_organization_namespace_id, brand_organization_id)
VALUES ('30000000-0000-7000-8000-000000000001', '62000002-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '61000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
INSERT INTO commercial_volume_measuring_device_models (namespace_id, id, organization_namespace_id, organization_id, volume_measuring_device_model_namespace_id, volume_measuring_device_model_id, volume_measuring_device_model_organization_namespace_id, volume_measuring_device_model_organization_id)
VALUES ('30000000-0000-7000-8000-000000000001', '62000002-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '62000002-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($statement$DELETE FROM resources WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = '62000002-0000-7000-8000-000000000001'; SET CONSTRAINTS ALL IMMEDIATE$statement$, '23503', NULL, 'volume_measuring_device base model deletion preserves independent commercial model');
SELECT pg_temp.new_model('62000003-0000-7000-8000-000000000001', 'ball_mill_machine base', NULL, 'ball_mill_machine_models');
INSERT INTO physical_asset_models (namespace_id, id, organization_namespace_id, organization_id)
VALUES ('30000000-0000-7000-8000-000000000001', '62000003-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
INSERT INTO ball_mill_machine_models (namespace_id, id, organization_namespace_id, organization_id)
VALUES ('30000000-0000-7000-8000-000000000001', '62000003-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
SELECT pg_temp.new_model('62000003-0000-7000-8000-000000000002', 'ball_mill_machine commercial', '62000003-0000-7000-8000-000000000001', 'commercial_ball_mill_machine_models');
INSERT INTO physical_asset_models (namespace_id, id, organization_namespace_id, organization_id)
VALUES ('30000000-0000-7000-8000-000000000001', '62000003-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
INSERT INTO ball_mill_machine_models (namespace_id, id, organization_namespace_id, organization_id)
VALUES ('30000000-0000-7000-8000-000000000001', '62000003-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
INSERT INTO commercial_products (namespace_id, id, organization_namespace_id, organization_id, brand_namespace_id, brand_id, brand_organization_namespace_id, brand_organization_id)
VALUES ('30000000-0000-7000-8000-000000000001', '62000003-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '61000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
INSERT INTO commercial_ball_mill_machine_models (namespace_id, id, organization_namespace_id, organization_id, ball_mill_machine_model_namespace_id, ball_mill_machine_model_id, ball_mill_machine_model_organization_namespace_id, ball_mill_machine_model_organization_id)
VALUES ('30000000-0000-7000-8000-000000000001', '62000003-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '62000003-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($statement$DELETE FROM resources WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = '62000003-0000-7000-8000-000000000001'; SET CONSTRAINTS ALL IMMEDIATE$statement$, '23503', NULL, 'ball_mill_machine base model deletion preserves independent commercial model');
SELECT pg_temp.new_model('62000004-0000-7000-8000-000000000001', 'centrifuge base', NULL, 'centrifuge_models');
INSERT INTO physical_asset_models (namespace_id, id, organization_namespace_id, organization_id)
VALUES ('30000000-0000-7000-8000-000000000001', '62000004-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
INSERT INTO centrifuge_models (namespace_id, id, organization_namespace_id, organization_id)
VALUES ('30000000-0000-7000-8000-000000000001', '62000004-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
SELECT pg_temp.new_model('62000004-0000-7000-8000-000000000002', 'centrifuge commercial', '62000004-0000-7000-8000-000000000001', 'commercial_centrifuge_models');
INSERT INTO physical_asset_models (namespace_id, id, organization_namespace_id, organization_id)
VALUES ('30000000-0000-7000-8000-000000000001', '62000004-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
INSERT INTO centrifuge_models (namespace_id, id, organization_namespace_id, organization_id)
VALUES ('30000000-0000-7000-8000-000000000001', '62000004-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
INSERT INTO commercial_products (namespace_id, id, organization_namespace_id, organization_id, brand_namespace_id, brand_id, brand_organization_namespace_id, brand_organization_id)
VALUES ('30000000-0000-7000-8000-000000000001', '62000004-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '61000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
INSERT INTO commercial_centrifuge_models (namespace_id, id, organization_namespace_id, organization_id, centrifuge_model_namespace_id, centrifuge_model_id, centrifuge_model_organization_namespace_id, centrifuge_model_organization_id)
VALUES ('30000000-0000-7000-8000-000000000001', '62000004-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '62000004-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($statement$DELETE FROM resources WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = '62000004-0000-7000-8000-000000000001'; SET CONSTRAINTS ALL IMMEDIATE$statement$, '23503', NULL, 'centrifuge base model deletion preserves independent commercial model');
SELECT pg_temp.new_model('62000005-0000-7000-8000-000000000001', 'freeze_dryer base', NULL, 'freeze_dryer_models');
INSERT INTO physical_asset_models (namespace_id, id, organization_namespace_id, organization_id)
VALUES ('30000000-0000-7000-8000-000000000001', '62000005-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
INSERT INTO freeze_dryer_models (namespace_id, id, organization_namespace_id, organization_id)
VALUES ('30000000-0000-7000-8000-000000000001', '62000005-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
SELECT pg_temp.new_model('62000005-0000-7000-8000-000000000002', 'freeze_dryer commercial', '62000005-0000-7000-8000-000000000001', 'commercial_freeze_dryer_models');
INSERT INTO physical_asset_models (namespace_id, id, organization_namespace_id, organization_id)
VALUES ('30000000-0000-7000-8000-000000000001', '62000005-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
INSERT INTO freeze_dryer_models (namespace_id, id, organization_namespace_id, organization_id)
VALUES ('30000000-0000-7000-8000-000000000001', '62000005-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
INSERT INTO commercial_products (namespace_id, id, organization_namespace_id, organization_id, brand_namespace_id, brand_id, brand_organization_namespace_id, brand_organization_id)
VALUES ('30000000-0000-7000-8000-000000000001', '62000005-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '61000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
INSERT INTO commercial_freeze_dryer_models (namespace_id, id, organization_namespace_id, organization_id, freeze_dryer_model_namespace_id, freeze_dryer_model_id, freeze_dryer_model_organization_namespace_id, freeze_dryer_model_organization_id)
VALUES ('30000000-0000-7000-8000-000000000001', '62000005-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '62000005-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($statement$DELETE FROM resources WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = '62000005-0000-7000-8000-000000000001'; SET CONSTRAINTS ALL IMMEDIATE$statement$, '23503', NULL, 'freeze_dryer base model deletion preserves independent commercial model');
SELECT pg_temp.new_model('62000006-0000-7000-8000-000000000001', 'freezer base', NULL, 'freezer_models');
INSERT INTO physical_asset_models (namespace_id, id, organization_namespace_id, organization_id)
VALUES ('30000000-0000-7000-8000-000000000001', '62000006-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
INSERT INTO freezer_models (namespace_id, id, organization_namespace_id, organization_id)
VALUES ('30000000-0000-7000-8000-000000000001', '62000006-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
SELECT pg_temp.new_model('62000006-0000-7000-8000-000000000002', 'freezer commercial', '62000006-0000-7000-8000-000000000001', 'commercial_freezer_models');
INSERT INTO physical_asset_models (namespace_id, id, organization_namespace_id, organization_id)
VALUES ('30000000-0000-7000-8000-000000000001', '62000006-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
INSERT INTO freezer_models (namespace_id, id, organization_namespace_id, organization_id)
VALUES ('30000000-0000-7000-8000-000000000001', '62000006-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
INSERT INTO commercial_products (namespace_id, id, organization_namespace_id, organization_id, brand_namespace_id, brand_id, brand_organization_namespace_id, brand_organization_id)
VALUES ('30000000-0000-7000-8000-000000000001', '62000006-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '61000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
INSERT INTO commercial_freezer_models (namespace_id, id, organization_namespace_id, organization_id, freezer_model_namespace_id, freezer_model_id, freezer_model_organization_namespace_id, freezer_model_organization_id)
VALUES ('30000000-0000-7000-8000-000000000001', '62000006-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '62000006-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($statement$DELETE FROM resources WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = '62000006-0000-7000-8000-000000000001'; SET CONSTRAINTS ALL IMMEDIATE$statement$, '23503', NULL, 'freezer base model deletion preserves independent commercial model');
SELECT pg_temp.new_model('62000007-0000-7000-8000-000000000001', 'geopositioning_device base', NULL, 'geopositioning_device_models');
INSERT INTO physical_asset_models (namespace_id, id, organization_namespace_id, organization_id)
VALUES ('30000000-0000-7000-8000-000000000001', '62000007-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
INSERT INTO geopositioning_device_models (namespace_id, id, organization_namespace_id, organization_id)
VALUES ('30000000-0000-7000-8000-000000000001', '62000007-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
SELECT pg_temp.new_model('62000007-0000-7000-8000-000000000002', 'geopositioning_device commercial', '62000007-0000-7000-8000-000000000001', 'commercial_geopositioning_device_models');
INSERT INTO physical_asset_models (namespace_id, id, organization_namespace_id, organization_id)
VALUES ('30000000-0000-7000-8000-000000000001', '62000007-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
INSERT INTO geopositioning_device_models (namespace_id, id, organization_namespace_id, organization_id)
VALUES ('30000000-0000-7000-8000-000000000001', '62000007-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
INSERT INTO commercial_products (namespace_id, id, organization_namespace_id, organization_id, brand_namespace_id, brand_id, brand_organization_namespace_id, brand_organization_id)
VALUES ('30000000-0000-7000-8000-000000000001', '62000007-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '61000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
INSERT INTO commercial_geopositioning_device_models (namespace_id, id, organization_namespace_id, organization_id, geopositioning_device_model_namespace_id, geopositioning_device_model_id, geopositioning_device_model_organization_namespace_id, geopositioning_device_model_organization_id)
VALUES ('30000000-0000-7000-8000-000000000001', '62000007-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '62000007-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($statement$DELETE FROM resources WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = '62000007-0000-7000-8000-000000000001'; SET CONSTRAINTS ALL IMMEDIATE$statement$, '23503', NULL, 'geopositioning_device base model deletion preserves independent commercial model');
SELECT pg_temp.new_model('62000008-0000-7000-8000-000000000001', 'camera base', NULL, 'camera_models');
INSERT INTO physical_asset_models (namespace_id, id, organization_namespace_id, organization_id)
VALUES ('30000000-0000-7000-8000-000000000001', '62000008-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
INSERT INTO camera_models (namespace_id, id, organization_namespace_id, organization_id)
VALUES ('30000000-0000-7000-8000-000000000001', '62000008-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
SELECT pg_temp.new_model('62000008-0000-7000-8000-000000000002', 'camera commercial', '62000008-0000-7000-8000-000000000001', 'commercial_camera_models');
INSERT INTO physical_asset_models (namespace_id, id, organization_namespace_id, organization_id)
VALUES ('30000000-0000-7000-8000-000000000001', '62000008-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
INSERT INTO camera_models (namespace_id, id, organization_namespace_id, organization_id)
VALUES ('30000000-0000-7000-8000-000000000001', '62000008-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
INSERT INTO commercial_products (namespace_id, id, organization_namespace_id, organization_id, brand_namespace_id, brand_id, brand_organization_namespace_id, brand_organization_id)
VALUES ('30000000-0000-7000-8000-000000000001', '62000008-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '61000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
INSERT INTO commercial_camera_models (namespace_id, id, organization_namespace_id, organization_id, camera_model_namespace_id, camera_model_id, camera_model_organization_namespace_id, camera_model_organization_id)
VALUES ('30000000-0000-7000-8000-000000000001', '62000008-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '62000008-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($statement$DELETE FROM resources WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = '62000008-0000-7000-8000-000000000001'; SET CONSTRAINTS ALL IMMEDIATE$statement$, '23503', NULL, 'camera base model deletion preserves independent commercial model');
SELECT pg_temp.new_model('62000009-0000-7000-8000-000000000001', 'mass_spectrometer base', NULL, 'mass_spectrometer_models');
INSERT INTO physical_asset_models (namespace_id, id, organization_namespace_id, organization_id)
VALUES ('30000000-0000-7000-8000-000000000001', '62000009-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
INSERT INTO mass_spectrometer_models (namespace_id, id, organization_namespace_id, organization_id)
VALUES ('30000000-0000-7000-8000-000000000001', '62000009-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
SELECT pg_temp.new_model('62000009-0000-7000-8000-000000000002', 'mass_spectrometer commercial', '62000009-0000-7000-8000-000000000001', 'commercial_mass_spectrometer_models');
INSERT INTO physical_asset_models (namespace_id, id, organization_namespace_id, organization_id)
VALUES ('30000000-0000-7000-8000-000000000001', '62000009-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
INSERT INTO mass_spectrometer_models (namespace_id, id, organization_namespace_id, organization_id)
VALUES ('30000000-0000-7000-8000-000000000001', '62000009-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
INSERT INTO commercial_products (namespace_id, id, organization_namespace_id, organization_id, brand_namespace_id, brand_id, brand_organization_namespace_id, brand_organization_id)
VALUES ('30000000-0000-7000-8000-000000000001', '62000009-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '61000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
INSERT INTO commercial_mass_spectrometer_models (namespace_id, id, organization_namespace_id, organization_id, mass_spectrometer_model_namespace_id, mass_spectrometer_model_id, mass_spectrometer_model_organization_namespace_id, mass_spectrometer_model_organization_id)
VALUES ('30000000-0000-7000-8000-000000000001', '62000009-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '62000009-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($statement$DELETE FROM resources WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = '62000009-0000-7000-8000-000000000001'; SET CONSTRAINTS ALL IMMEDIATE$statement$, '23503', NULL, 'mass_spectrometer base model deletion preserves independent commercial model');
SELECT pg_temp.new_model('62000010-0000-7000-8000-000000000001', 'personal_protective_equipment base', NULL, 'personal_protective_equipment_models');
INSERT INTO physical_asset_models (namespace_id, id, organization_namespace_id, organization_id)
VALUES ('30000000-0000-7000-8000-000000000001', '62000010-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
INSERT INTO personal_protective_equipment_models (namespace_id, id, organization_namespace_id, organization_id)
VALUES ('30000000-0000-7000-8000-000000000001', '62000010-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
SELECT pg_temp.new_model('62000010-0000-7000-8000-000000000002', 'personal_protective_equipment commercial', '62000010-0000-7000-8000-000000000001', 'commercial_personal_protective_equipment_models');
INSERT INTO physical_asset_models (namespace_id, id, organization_namespace_id, organization_id)
VALUES ('30000000-0000-7000-8000-000000000001', '62000010-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
INSERT INTO personal_protective_equipment_models (namespace_id, id, organization_namespace_id, organization_id)
VALUES ('30000000-0000-7000-8000-000000000001', '62000010-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
INSERT INTO commercial_products (namespace_id, id, organization_namespace_id, organization_id, brand_namespace_id, brand_id, brand_organization_namespace_id, brand_organization_id)
VALUES ('30000000-0000-7000-8000-000000000001', '62000010-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '61000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
INSERT INTO commercial_personal_protective_equipment_models (namespace_id, id, organization_namespace_id, organization_id, personal_protective_equipment_model_namespace_id, personal_protective_equipment_model_id, personal_protective_equipment_model_organization_namespace_id, personal_protective_equipment_model_organization_id)
VALUES ('30000000-0000-7000-8000-000000000001', '62000010-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '62000010-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($statement$DELETE FROM resources WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = '62000010-0000-7000-8000-000000000001'; SET CONSTRAINTS ALL IMMEDIATE$statement$, '23503', NULL, 'personal_protective_equipment base model deletion preserves independent commercial model');
SELECT pg_temp.new_model('62000011-0000-7000-8000-000000000001', 'pipette_tip base', NULL, 'pipette_tip_models');
INSERT INTO physical_asset_models (namespace_id, id, organization_namespace_id, organization_id)
VALUES ('30000000-0000-7000-8000-000000000001', '62000011-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
INSERT INTO pipette_tip_models (namespace_id, id, organization_namespace_id, organization_id)
VALUES ('30000000-0000-7000-8000-000000000001', '62000011-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
SELECT pg_temp.new_model('62000011-0000-7000-8000-000000000002', 'pipette_tip commercial', '62000011-0000-7000-8000-000000000001', 'commercial_pipette_tip_models');
INSERT INTO physical_asset_models (namespace_id, id, organization_namespace_id, organization_id)
VALUES ('30000000-0000-7000-8000-000000000001', '62000011-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
INSERT INTO pipette_tip_models (namespace_id, id, organization_namespace_id, organization_id)
VALUES ('30000000-0000-7000-8000-000000000001', '62000011-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
INSERT INTO commercial_products (namespace_id, id, organization_namespace_id, organization_id, brand_namespace_id, brand_id, brand_organization_namespace_id, brand_organization_id)
VALUES ('30000000-0000-7000-8000-000000000001', '62000011-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '61000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
INSERT INTO commercial_pipette_tip_models (namespace_id, id, organization_namespace_id, organization_id, pipette_tip_model_namespace_id, pipette_tip_model_id, pipette_tip_model_organization_namespace_id, pipette_tip_model_organization_id)
VALUES ('30000000-0000-7000-8000-000000000001', '62000011-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '62000011-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($statement$DELETE FROM resources WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = '62000011-0000-7000-8000-000000000001'; SET CONSTRAINTS ALL IMMEDIATE$statement$, '23503', NULL, 'pipette_tip base model deletion preserves independent commercial model');
SELECT pg_temp.new_model('62000012-0000-7000-8000-000000000001', 'marker base', NULL, 'marker_models');
INSERT INTO physical_asset_models (namespace_id, id, organization_namespace_id, organization_id)
VALUES ('30000000-0000-7000-8000-000000000001', '62000012-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
INSERT INTO marker_models (namespace_id, id, organization_namespace_id, organization_id)
VALUES ('30000000-0000-7000-8000-000000000001', '62000012-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
SELECT pg_temp.new_model('62000012-0000-7000-8000-000000000002', 'marker commercial', '62000012-0000-7000-8000-000000000001', 'commercial_marker_models');
INSERT INTO physical_asset_models (namespace_id, id, organization_namespace_id, organization_id)
VALUES ('30000000-0000-7000-8000-000000000001', '62000012-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
INSERT INTO marker_models (namespace_id, id, organization_namespace_id, organization_id)
VALUES ('30000000-0000-7000-8000-000000000001', '62000012-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
INSERT INTO commercial_products (namespace_id, id, organization_namespace_id, organization_id, brand_namespace_id, brand_id, brand_organization_namespace_id, brand_organization_id)
VALUES ('30000000-0000-7000-8000-000000000001', '62000012-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '61000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
INSERT INTO commercial_marker_models (namespace_id, id, organization_namespace_id, organization_id, marker_model_namespace_id, marker_model_id, marker_model_organization_namespace_id, marker_model_organization_id)
VALUES ('30000000-0000-7000-8000-000000000001', '62000012-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '62000012-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($statement$DELETE FROM resources WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = '62000012-0000-7000-8000-000000000001'; SET CONSTRAINTS ALL IMMEDIATE$statement$, '23503', NULL, 'marker base model deletion preserves independent commercial model');
SELECT pg_temp.new_model('63000000-0000-7000-8000-000000000001', 'Product model', NULL, 'commercial_products');
INSERT INTO commercial_products (namespace_id, id, organization_namespace_id, organization_id, brand_namespace_id, brand_id, brand_organization_namespace_id, brand_organization_id)
VALUES ('30000000-0000-7000-8000-000000000001', '63000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '61000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
SELECT pg_temp.new_model('63000000-0000-7000-8000-000000000002', 'Lot model', '63000000-0000-7000-8000-000000000001', 'commercial_product_lots');
INSERT INTO physical_asset_models (namespace_id, id, organization_namespace_id, organization_id)
VALUES ('30000000-0000-7000-8000-000000000001', '63000000-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
INSERT INTO commercial_product_lots (namespace_id, id, organization_namespace_id, organization_id, project_namespace_id, project_id, lot, product_model_namespace_id, product_model_id, parent_model_organization_namespace_id, parent_model_organization_id)
VALUES ('30000000-0000-7000-8000-000000000001', '63000000-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '50000000-0000-7000-8000-000000000001', 'Lot 1', '30000000-0000-7000-8000-000000000001', '63000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($statement$DELETE FROM resources WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = '63000000-0000-7000-8000-000000000001'; SET CONSTRAINTS ALL IMMEDIATE$statement$, '23503', NULL, 'product deletion preserves independent lot');
SET CONSTRAINTS ALL DEFERRED;
SELECT pg_temp.new_model('64000000-0000-7000-8000-000000000001', 'Container model', NULL, 'container_models');
SELECT pg_temp.new_model('64000000-0000-7000-8000-000000000002', 'Contained model', NULL, 'physical_asset_models');
INSERT INTO physical_asset_models (namespace_id, id, organization_namespace_id, organization_id) VALUES
    ('30000000-0000-7000-8000-000000000001', '64000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001'),
    ('30000000-0000-7000-8000-000000000001', '64000000-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
INSERT INTO container_models (namespace_id, id, organization_namespace_id, organization_id)
VALUES ('30000000-0000-7000-8000-000000000001', '64000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
SELECT pg_temp.create_ownable('64000000-0000-7000-8000-000000000003');
INSERT INTO container_compatibility_rules
    (namespace_id, id, organization_namespace_id, organization_id, project_namespace_id, project_id, table_name_id, container_model_namespace_id, container_model_id, contained_asset_model_namespace_id, contained_asset_model_id, contained_asset_model_organization_namespace_id, contained_asset_model_organization_id)
VALUES ('30000000-0000-7000-8000-000000000001', '64000000-0000-7000-8000-000000000003', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001',
    '30000000-0000-7000-8000-000000000001', '50000000-0000-7000-8000-000000000001', 'container_compatibility_rules',
    '30000000-0000-7000-8000-000000000001', '64000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', '64000000-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001');
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
SELECT throws_ok($statement$DELETE FROM resources WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = '64000000-0000-7000-8000-000000000001'; SET CONSTRAINTS ALL IMMEDIATE$statement$, :'restrict_violation', NULL, 'container_models deletion preserves independent compatibility rule');
SELECT throws_ok($statement$DELETE FROM resources WHERE namespace_id = '30000000-0000-7000-8000-000000000001' AND id = '64000000-0000-7000-8000-000000000002'; SET CONSTRAINTS ALL IMMEDIATE$statement$, :'restrict_violation', NULL, 'physical_asset_models deletion preserves independent compatibility rule');
RESET ROLE;
SELECT * FROM finish();
ROLLBACK;
