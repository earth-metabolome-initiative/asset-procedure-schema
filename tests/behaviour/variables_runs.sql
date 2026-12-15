\set ON_ERROR_STOP 1
SET search_path = public, test_tools;
BEGIN;
\ir ../fixture.sql
SELECT plan(2);

-- A scan model and one scan, whose file the founder attaches before the scan names it.
SELECT pg_temp.new_model('d1000000-0000-7000-8000-000000000001', 'scan model', NULL, 'digital_asset_models');
INSERT INTO digital_asset_models (namespace_id, id, organization_namespace_id, organization_id, mime_type) VALUES
  ('30000000-0000-7000-8000-000000000001', 'd1000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001',
    '20000000-0000-7000-8000-000000000001', 'application/pdf');
SELECT pg_temp.new_asset('d1000000-0000-7000-8000-000000000002', 'scan', 'd1000000-0000-7000-8000-000000000001', 'digital_assets');

SELECT lives_ok($$
  INSERT INTO connetto_file_attachments (organization_namespace_id, organization_id, resource_namespace_id, resource_id, file_id, attached_by_user_id)
    VALUES ('30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001',
      'd1000000-0000-7000-8000-000000000002', decode(repeat('ab', 32), 'hex'), '10000000-0000-7000-8000-000000000001');
  INSERT INTO digital_assets (namespace_id, id, organization_namespace_id, organization_id, digital_asset_model_namespace_id, digital_asset_model_id,
      digital_asset_model_organization_namespace_id, digital_asset_model_organization_id, file_id)
    VALUES ('30000000-0000-7000-8000-000000000001', 'd1000000-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000001',
      '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', 'd1000000-0000-7000-8000-000000000001',
      '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001', decode(repeat('ab', 32), 'hex'))$$,
  'a writer attaches a file to a digital asset and then names it on the digital asset');
SELECT is((SELECT octet_length(file_id) FROM digital_assets WHERE id = 'd1000000-0000-7000-8000-000000000002'), 32,
  'a file identity of 32 bytes is stored');
SELECT * FROM finish();
ROLLBACK;
