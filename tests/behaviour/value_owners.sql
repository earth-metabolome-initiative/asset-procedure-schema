\set ON_ERROR_STOP 1
SET search_path = public, postgis, test_tools;
BEGIN;
\ir ../fixture.sql
SELECT plan(7);
-- The SQLSTATE a statement fails with, or `accepted`.
CREATE FUNCTION pg_temp.refusal(statement TEXT) RETURNS TEXT LANGUAGE plpgsql AS $$
BEGIN
  EXECUTE statement;
  RETURN 'accepted';
EXCEPTION WHEN OTHERS THEN
  RETURN SQLSTATE;
END
$$;
SELECT pg_temp.new_template('0e000000-0000-7000-8000-000000000001', 'owner');
INSERT INTO value_declarations (namespace_id, id, organization_namespace_id, organization_id, owner_namespace_id, owner_id,
    table_name_id, value_kind_id, storage_id)
  VALUES ('30000000-0000-7000-8000-000000000001', '0e000000-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000001', '20000000-0000-7000-8000-000000000001',
    '30000000-0000-7000-8000-000000000001', '0e000000-0000-7000-8000-000000000001', 'procedure_template_variables', 'boolean', 'boolean');
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;

-- Owners of a declaration or a value, whose readers the policies find by the kind `ownable`. `kind_column` and `kind_value` name the owner's kind.
CREATE FUNCTION pg_temp.declaration_of(owner UUID, kind_column TEXT DEFAULT '', kind_value TEXT DEFAULT '') RETURNS TEXT LANGUAGE sql AS $$
  SELECT pg_temp.refusal(format($statement$INSERT INTO public.value_declarations (namespace_id, id, organization_namespace_id, organization_id,
      owner_namespace_id, owner_id, table_name_id, value_kind_id, storage_id%s)
    VALUES ('30000000-0000-7000-8000-000000000001', '0e000000-0000-7000-8000-000000000003', '30000000-0000-7000-8000-000000000001',
      '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', %L, 'procedure_template_variables', 'boolean',
      'boolean'%s); SET CONSTRAINTS ALL IMMEDIATE$statement$, kind_column, owner, kind_value))
$$;
CREATE FUNCTION pg_temp.value_owned_by(owner UUID, kind_column TEXT DEFAULT '', kind_value TEXT DEFAULT '') RETURNS TEXT LANGUAGE sql AS $$
  SELECT pg_temp.refusal(format($statement$INSERT INTO public.values (namespace_id, id, organization_namespace_id, organization_id,
      resource_namespace_id, resource_id, table_name_id, declaration_namespace_id, declaration_id, declaration_owner_namespace_id,
      declaration_owner_id, value_kind_id, storage_id, boolean_value%s)
    VALUES ('30000000-0000-7000-8000-000000000001', '0e000000-0000-7000-8000-000000000004', '30000000-0000-7000-8000-000000000001',
      '20000000-0000-7000-8000-000000000001', '30000000-0000-7000-8000-000000000001', %L, 'procedure_template_argument_values',
      '30000000-0000-7000-8000-000000000001', '0e000000-0000-7000-8000-000000000002', '30000000-0000-7000-8000-000000000001',
      '0e000000-0000-7000-8000-000000000001', 'boolean', 'boolean', TRUE%s);
    SET CONSTRAINTS ALL IMMEDIATE$statement$, kind_column, owner, kind_value))
$$;
SELECT is(pg_temp.declaration_of('50000000-0000-7000-8000-000000000001'), '23503', 'a project cannot own a declaration');
SELECT is(pg_temp.declaration_of('50000000-0000-7000-8000-000000000001', ', owner_kind', ', ''project'''), '23514',
  'a declaration cannot name its owner a project');
SELECT is(pg_temp.declaration_of('50000000-0000-7000-8000-000000000001', ', owner_kind', ', NULL'), '23502',
  'a declaration with an owner names the kind of that owner');
SELECT is(pg_temp.value_owned_by('50000000-0000-7000-8000-000000000001'), '23503', 'a project cannot own a value');
SELECT is(pg_temp.value_owned_by('50000000-0000-7000-8000-000000000001', ', owner_kind', ', ''project'''), '23514',
  'a value cannot name its owner a project');
SELECT is(pg_temp.declaration_of('0e000000-0000-7000-8000-000000000001'), 'accepted', 'a template owns a declaration');
SET CONSTRAINTS ALL DEFERRED;
SELECT is(pg_temp.value_owned_by('0e000000-0000-7000-8000-000000000001'), 'accepted', 'a template owns a value');
SET CONSTRAINTS ALL DEFERRED;
SELECT * FROM finish();
ROLLBACK;
