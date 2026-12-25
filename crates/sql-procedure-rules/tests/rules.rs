//! Isolated procedure rule contracts.

use pg_diesel::PgDieselDatabase;
use sql_procedure_rules::{column_rules::AssetModelColumnNaming, table_rules::*};
use sqlippy::prelude::*;

const ROOTS: &str = "CREATE TABLE procedure_templates (namespace_id UUID, id UUID, PRIMARY KEY (namespace_id, id)); CREATE TABLE procedures (namespace_id UUID, id UUID, PRIMARY KEY (namespace_id, id), organization_namespace_id UUID, organization_id UUID, procedure_template_namespace_id UUID, procedure_template_id UUID, status_id TEXT, UNIQUE (namespace_id, id, procedure_template_namespace_id, procedure_template_id, status_id), UNIQUE (namespace_id, id, procedure_template_namespace_id, procedure_template_id, status_id, organization_namespace_id, organization_id));";
const TEMPLATE: &str = "CREATE TABLE weighing_procedure_templates (namespace_id UUID, id UUID, PRIMARY KEY (namespace_id, id), FOREIGN KEY (namespace_id, id) REFERENCES procedure_templates(namespace_id, id), organization_namespace_id UUID, organization_id UUID, UNIQUE (namespace_id, id, organization_namespace_id, organization_id), weighed_slot_namespace_id UUID, weighed_slot_id UUID, weighed_model_namespace_id UUID, weighed_model_id UUID, weighed_slot_role_id TEXT, FOREIGN KEY (weighed_slot_namespace_id, weighed_slot_id, namespace_id, id, weighed_model_namespace_id, weighed_model_id, weighed_slot_role_id, organization_namespace_id, organization_id) REFERENCES procedure_template_slots(namespace_id, id, procedure_template_namespace_id, procedure_template_id, asset_model_namespace_id, asset_model_id, role_id, organization_namespace_id, organization_id)); CREATE TRIGGER guard BEFORE INSERT OR UPDATE OR DELETE ON weighing_procedure_templates FOR EACH ROW EXECUTE FUNCTION guard_procedure_template_subtype();";
const SLOTS: &str = "CREATE TABLE procedure_template_slots (namespace_id UUID, id UUID, PRIMARY KEY (namespace_id, id), organization_namespace_id UUID, organization_id UUID, procedure_template_namespace_id UUID, procedure_template_id UUID, asset_model_namespace_id UUID, asset_model_id UUID, role_id TEXT, UNIQUE (namespace_id, id, procedure_template_namespace_id, procedure_template_id, asset_model_namespace_id, asset_model_id, role_id), UNIQUE (namespace_id, id, procedure_template_namespace_id, procedure_template_id, asset_model_namespace_id, asset_model_id, role_id, organization_namespace_id, organization_id));";
const TEMPLATE_KEY: &str = "FOREIGN KEY (weighing_procedure_template_namespace_id, weighing_procedure_template_id, weighing_procedure_template_organization_namespace_id, weighing_procedure_template_organization_id) REFERENCES weighing_procedure_templates(namespace_id, id, organization_namespace_id, organization_id)";
const PROCEDURE: &str = "CREATE TABLE weighing_procedures (namespace_id UUID, id UUID, PRIMARY KEY (namespace_id, id), FOREIGN KEY (namespace_id, id) REFERENCES procedures(namespace_id, id), organization_namespace_id UUID, organization_id UUID, weighing_procedure_template_namespace_id UUID, weighing_procedure_template_id UUID, weighing_procedure_template_organization_namespace_id UUID, weighing_procedure_template_organization_id UUID, FOREIGN KEY (weighing_procedure_template_namespace_id, weighing_procedure_template_id, weighing_procedure_template_organization_namespace_id, weighing_procedure_template_organization_id) REFERENCES weighing_procedure_templates(namespace_id, id, organization_namespace_id, organization_id), status_id TEXT, FOREIGN KEY (namespace_id, id, weighing_procedure_template_namespace_id, weighing_procedure_template_id, status_id, organization_namespace_id, organization_id) REFERENCES procedures(namespace_id, id, procedure_template_namespace_id, procedure_template_id, status_id, organization_namespace_id, organization_id) DEFERRABLE INITIALLY DEFERRED); CREATE TRIGGER guard BEFORE INSERT OR UPDATE OR DELETE ON weighing_procedures FOR EACH ROW EXECUTE FUNCTION guard_procedure_subtype();";
const SUPPORT: &str = "CREATE ROLE authenticated; CREATE ROLE bot_installation; CREATE ROLE delegated; CREATE ROLE unrelated; CREATE FUNCTION guard_procedure_template_subtype() RETURNS TRIGGER LANGUAGE plpgsql AS $$ BEGIN RETURN NEW; END $$; CREATE FUNCTION guard_procedure_subtype() RETURNS TRIGGER LANGUAGE plpgsql AS $$ BEGIN RETURN NEW; END $$; CREATE FUNCTION wrong_guard() RETURNS TRIGGER LANGUAGE plpgsql AS $$ BEGIN RETURN NEW; END $$;";

fn check(
    rule: impl TableRule<Database = PgDieselDatabase> + 'static,
    sql: &str,
    violation: Option<&str>,
) {
    let database = parse(&format!("{SUPPORT}{sql}"));
    let mut constrainer = GenericConstrainer::default();
    constrainer.register_table_rule(Box::new(rule));
    match violation {
        None => constrainer.validate_schema(&database).unwrap(),
        Some(message) => {
            let error = constrainer.validate_schema(&database).unwrap_err().to_string();
            assert!(error.contains(message), "{error}");
        }
    }
}

#[test]
fn procedure_names() {
    for (name, violation) in
        [("weighing_procedures", None), ("weighing", Some("must end with _procedures"))]
    {
        check(
            ProcedureDescendantNaming::default(),
            &format!(
                "{ROOTS} CREATE TABLE {name} (namespace_id UUID, id UUID, PRIMARY KEY (namespace_id, id), FOREIGN KEY (namespace_id, id) REFERENCES procedures(namespace_id, id));"
            ),
            violation,
        );
    }
}

#[test]
fn template_names() {
    for (name, violation) in [
        ("weighing_procedure_templates", None),
        ("weighing", Some("must end with _procedure_templates")),
    ] {
        check(
            ProcedureTemplateDescendantNaming::default(),
            &format!(
                "{ROOTS} CREATE TABLE {name} (namespace_id UUID, id UUID, PRIMARY KEY (namespace_id, id), FOREIGN KEY (namespace_id, id) REFERENCES procedure_templates(namespace_id, id));"
            ),
            violation,
        );
    }
}

#[test]
fn matching_tables() {
    let template = "CREATE TABLE weighing_procedure_templates (namespace_id UUID, id UUID, PRIMARY KEY (namespace_id, id), FOREIGN KEY (namespace_id, id) REFERENCES procedure_templates(namespace_id, id));";
    let procedure = "CREATE TABLE weighing_procedures (namespace_id UUID, id UUID, PRIMARY KEY (namespace_id, id), FOREIGN KEY (namespace_id, id) REFERENCES procedures(namespace_id, id));";
    check(
        MatchingProcedureAndTemplateTables::default(),
        &format!("{ROOTS}{template}{procedure}"),
        None,
    );
    for schema in [template, procedure] {
        check(
            MatchingProcedureAndTemplateTables::default(),
            &format!("{ROOTS}{schema}"),
            Some("matching subtype table"),
        );
    }
}

#[test]
fn template_slots() {
    let schema = format!("{ROOTS}{SLOTS}{TEMPLATE}");
    check(TypedTemplateSubtype::default(), &schema, None);
    for (before, after, violation) in [
        ("weighed_slot_namespace_id UUID,", "", "requires weighed_slot_namespace_id"),
        ("weighed_model_namespace_id UUID,", "", "requires weighed_model_namespace_id"),
        ("weighed_model_id UUID,", "", "requires weighed_model_id"),
        ("weighed_slot_role_id TEXT,", "", "requires weighed_slot_role_id"),
        (
            "FOREIGN KEY (weighed_slot_namespace_id, weighed_slot_id, namespace_id, id, weighed_model_namespace_id, weighed_model_id, weighed_slot_role_id, organization_namespace_id, organization_id) REFERENCES procedure_template_slots(namespace_id, id, procedure_template_namespace_id, procedure_template_id, asset_model_namespace_id, asset_model_id, role_id, organization_namespace_id, organization_id)",
            "CHECK (true)",
            "slot ownership foreign key",
        ),
        (
            "(weighed_slot_namespace_id, weighed_slot_id, namespace_id, id, weighed_model_namespace_id, weighed_model_id, weighed_slot_role_id, organization_namespace_id, organization_id)",
            "(namespace_id, id, weighed_slot_namespace_id, weighed_slot_id, weighed_model_namespace_id, weighed_model_id, weighed_slot_role_id, organization_namespace_id, organization_id)",
            "slot ownership foreign key",
        ),
        (
            "weighed_slot_role_id, organization_namespace_id, organization_id) REFERENCES procedure_template_slots(namespace_id, id, procedure_template_namespace_id, procedure_template_id, asset_model_namespace_id, asset_model_id, role_id, organization_namespace_id, organization_id)",
            "weighed_slot_role_id) REFERENCES procedure_template_slots(namespace_id, id, procedure_template_namespace_id, procedure_template_id, asset_model_namespace_id, asset_model_id, role_id)",
            "slot ownership foreign key",
        ),
        ("guard_procedure_template_subtype()", "wrong_guard()", "guard_procedure_template_subtype"),
    ] {
        assert!(schema.contains(before), "{before}");
        let invalid = schema.replace(before, after);
        let invalid = if after.is_empty() {
            invalid.replace("FOREIGN KEY (weighed_slot_namespace_id, weighed_slot_id, namespace_id, id, weighed_model_namespace_id, weighed_model_id, weighed_slot_role_id, organization_namespace_id, organization_id) REFERENCES procedure_template_slots(namespace_id, id, procedure_template_namespace_id, procedure_template_id, asset_model_namespace_id, asset_model_id, role_id, organization_namespace_id, organization_id)", "CHECK (true)")
        } else {
            invalid
        };
        check(TypedTemplateSubtype::default(), &invalid, Some(violation));
    }
}

#[test]
fn procedure_status() {
    let schema = format!("{ROOTS}{SLOTS}{TEMPLATE}{PROCEDURE}");
    check(TypedProcedureSubtype::default(), &schema, None);
    for (before, after, violation) in [
        (
            "status_id TEXT, FOREIGN KEY (namespace_id, id, weighing_procedure_template_namespace_id, weighing_procedure_template_id, status_id, organization_namespace_id, organization_id) REFERENCES procedures(namespace_id, id, procedure_template_namespace_id, procedure_template_id, status_id, organization_namespace_id, organization_id) DEFERRABLE INITIALLY DEFERRED",
            "CHECK (true)",
            "requires status_id",
        ),
        (
            "DEFERRABLE INITIALLY DEFERRED",
            "DEFERRABLE INITIALLY IMMEDIATE",
            "status-copy foreign key",
        ),
        ("DEFERRABLE INITIALLY DEFERRED", "", "status-copy foreign key"),
        (
            "(namespace_id, id, weighing_procedure_template_namespace_id, weighing_procedure_template_id, status_id, organization_namespace_id, organization_id)",
            "(weighing_procedure_template_namespace_id, weighing_procedure_template_id, namespace_id, id, status_id, organization_namespace_id, organization_id)",
            "status-copy foreign key",
        ),
        (
            "status_id, organization_namespace_id, organization_id) REFERENCES procedures(namespace_id, id, procedure_template_namespace_id, procedure_template_id, status_id, organization_namespace_id, organization_id)",
            "status_id) REFERENCES procedures(namespace_id, id, procedure_template_namespace_id, procedure_template_id, status_id)",
            "status-copy foreign key",
        ),
        (
            TEMPLATE_KEY,
            "FOREIGN KEY (weighing_procedure_template_namespace_id, weighing_procedure_template_id) REFERENCES procedure_templates(namespace_id, id)",
            "typed template foreign key",
        ),
        (
            TEMPLATE_KEY,
            "FOREIGN KEY (weighing_procedure_template_namespace_id, weighing_procedure_template_id) REFERENCES weighing_procedure_templates(namespace_id, id)",
            "typed template foreign key",
        ),
        ("guard_procedure_subtype()", "wrong_guard()", "guard_procedure_subtype"),
    ] {
        assert!(schema.contains(before), "{before}");
        check(TypedProcedureSubtype::default(), &schema.replace(before, after), Some(violation));
    }
}

#[test]
fn typed_template_key_requires_namespace() {
    let schema = format!("{ROOTS}{SLOTS}{TEMPLATE}{PROCEDURE}").replace(
        TEMPLATE_KEY,
        "FOREIGN KEY (weighing_procedure_template_id, weighing_procedure_template_organization_namespace_id, weighing_procedure_template_organization_id) REFERENCES weighing_procedure_templates(id, organization_namespace_id, organization_id)",
    );
    let schema = schema.replace(
        "weighed_slot_role_id TEXT,",
        "weighed_slot_role_id TEXT, UNIQUE (id, organization_namespace_id, organization_id),",
    );
    check(TypedProcedureSubtype::default(), &schema, Some("typed template foreign key"));
}

#[test]
fn status_copy_requires_template_namespace() {
    let schema = format!("{ROOTS}{SLOTS}{TEMPLATE}{PROCEDURE}").replace(
        "id, weighing_procedure_template_namespace_id, weighing_procedure_template_id, status_id",
        "id, namespace_id, weighing_procedure_template_id, status_id",
    );
    check(TypedProcedureSubtype::default(), &schema, Some("status-copy foreign key"));
}

#[test]
fn quantities() {
    for root in ["procedures", "procedure_templates"] {
        for suffix in ["kg", "l", "k", "s", "pa", "hz", "rpm", "percentage"] {
            let schema = format!(
                "{ROOTS} CREATE TABLE typed (namespace_id UUID, id UUID, PRIMARY KEY (namespace_id, id), FOREIGN KEY (namespace_id, id) REFERENCES {root}(namespace_id, id), amount_{suffix} DOUBLE PRECISION, bead_count SMALLINT);"
            );
            check(QuantityUnits::default(), &schema, None);
            check(
                QuantityUnits::default(),
                &schema.replace("DOUBLE PRECISION", "REAL"),
                Some("DOUBLE PRECISION"),
            );
            check(
                QuantityUnits::default(),
                &schema.replace(&format!("amount_{suffix}"), "amount"),
                Some("unit suffix"),
            );
        }
    }
    check(QuantityUnits::default(), "CREATE TABLE unrelated (value DOUBLE PRECISION);", None);
}

#[test]
fn model_names() {
    for (name, violation) in
        [("weighed_model_id", None), ("weighed_id", Some("must end with _model_id"))]
    {
        let namespace_column = "weighed_model_namespace_id";
        let schema = format!(
            "{ROOTS} CREATE TABLE asset_models (namespace_id UUID, id UUID, PRIMARY KEY (namespace_id, id)); CREATE TABLE weighing_procedure_templates (namespace_id UUID, id UUID, PRIMARY KEY (namespace_id, id), FOREIGN KEY (namespace_id, id) REFERENCES procedure_templates(namespace_id, id), {namespace_column} UUID, {name} UUID, FOREIGN KEY ({namespace_column}, {name}) REFERENCES asset_models(namespace_id, id));"
        );
        let database = parse(&schema);
        let mut constrainer = GenericConstrainer::default();
        constrainer.register_column_rule(Box::new(AssetModelColumnNaming::default()));
        if let Some(message) = violation {
            let error = constrainer.validate_schema(&database).unwrap_err().to_string();
            assert!(error.contains(message), "{error}");
        } else {
            constrainer.validate_schema(&database).unwrap();
        }
    }
}

#[test]
fn model_organization_names() {
    for (namespace_column, column, violation) in [
        ("weighed_model_organization_namespace_id", "weighed_model_organization_id", None),
        (
            "weighed_organization_namespace_id",
            "weighed_model_organization_id",
            Some("must end with _model_organization_namespace_id"),
        ),
        (
            "weighed_model_organization_namespace_id",
            "weighed_organization_id",
            Some("must end with _model_organization_id"),
        ),
    ] {
        let schema = format!(
            "{ROOTS} CREATE TABLE asset_models (namespace_id UUID, id UUID, PRIMARY KEY (namespace_id, id), organization_namespace_id UUID, organization_id UUID, UNIQUE (namespace_id, id, organization_namespace_id, organization_id)); CREATE TABLE weighing_procedure_templates (namespace_id UUID, id UUID, PRIMARY KEY (namespace_id, id), FOREIGN KEY (namespace_id, id) REFERENCES procedure_templates(namespace_id, id), weighed_model_namespace_id UUID, weighed_model_id UUID, {namespace_column} UUID, {column} UUID, FOREIGN KEY (weighed_model_namespace_id, weighed_model_id, {namespace_column}, {column}) REFERENCES asset_models(namespace_id, id, organization_namespace_id, organization_id));"
        );
        let database = parse(&schema);
        let mut constrainer = GenericConstrainer::default();
        constrainer.register_column_rule(Box::new(AssetModelColumnNaming::default()));
        if let Some(message) = violation {
            let error = constrainer.validate_schema(&database).unwrap_err().to_string();
            assert!(error.contains(message), "{error}");
        } else {
            constrainer.validate_schema(&database).unwrap();
        }
    }
}

#[test]
fn model_namespace_names() {
    let metadata = AssetModelColumnNaming::<PgDieselDatabase>::default().metadata();
    for (schema, violation) in [
        (metadata.example.good.to_owned(), false),
        (metadata.example.good.replace("tool_model_namespace_id", "tool_namespace_id"), true),
        (metadata.example.bad.to_owned(), true),
    ] {
        let database = parse(&schema);
        let mut constrainer = GenericConstrainer::default();
        constrainer.register_column_rule(Box::new(AssetModelColumnNaming::default()));
        if violation {
            let error = constrainer.validate_schema(&database).unwrap_err().to_string();
            assert!(error.contains("must end with _model_namespace_id"), "{error}");
        } else {
            constrainer.validate_schema(&database).unwrap();
        }
    }
}

#[test]
fn model_archive_companions() {
    for root in ["procedure_templates", "procedures"] {
        for target in ["asset_models", "physical_asset_models"] {
            for (model_column, archive_column, violation) in [
                ("weighed_model_id", "weighed_model_archived", false),
                ("weighed_id", "weighed_model_archived", true),
                ("weighed_model_archived", "weighed_archived", true),
            ] {
                let schema = format!(
                    "{ROOTS} CREATE TABLE asset_models (namespace_id UUID, id UUID, PRIMARY KEY (namespace_id, id), archived BOOLEAN NOT NULL, UNIQUE (namespace_id, id, archived)); CREATE TABLE physical_asset_models (namespace_id UUID, id UUID, PRIMARY KEY (namespace_id, id), FOREIGN KEY (namespace_id, id) REFERENCES asset_models(namespace_id, id), archived BOOLEAN NOT NULL, UNIQUE (namespace_id, id, archived)); CREATE TABLE weighing_{root} (namespace_id UUID, id UUID, PRIMARY KEY (namespace_id, id), FOREIGN KEY (namespace_id, id) REFERENCES {root}(namespace_id, id), weighed_model_namespace_id UUID, {model_column} UUID, {archive_column} BOOLEAN NOT NULL, FOREIGN KEY ({archive_column}, weighed_model_namespace_id, {model_column}) REFERENCES {target}(archived, namespace_id, id));"
                );
                let database = parse(&schema);
                let mut constrainer = GenericConstrainer::default();
                constrainer.register_column_rule(Box::new(AssetModelColumnNaming::default()));
                if violation {
                    let error = constrainer.validate_schema(&database).unwrap_err().to_string();
                    assert!(error.contains("must end with _model_id"), "{error}");
                } else {
                    constrainer.validate_schema(&database).unwrap();
                }
            }
        }
    }
}

const BLOCKED: &str = "NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations()))";

#[test]
fn tenancy_blocks_each_caller_kind() {
    for role in ["authenticated", "bot_installation", "delegated"] {
        let schema = format!(
            "CREATE TABLE asset_models (namespace_id UUID, id UUID, PRIMARY KEY (namespace_id, id), organization_namespace_id UUID, organization_id UUID); GRANT SELECT, INSERT ON asset_models TO {role}; ALTER TABLE asset_models ENABLE ROW LEVEL SECURITY; ALTER TABLE asset_models FORCE ROW LEVEL SECURITY; CREATE POLICY asset_models_blocked ON asset_models AS RESTRICTIVE FOR ALL TO {role} USING ({BLOCKED}) WITH CHECK ({BLOCKED});"
        );
        check(OrganizationTenancy::default(), &schema, None);
        check(
            OrganizationTenancy::default(),
            &schema.replace(&format!("TO {role} USING"), "TO unrelated USING"),
            Some(&format!("for {role} SELECT")),
        );
        check(
            OrganizationTenancy::default(),
            &schema.replace(BLOCKED, "true").replace("organization_id UUID", "other_id UUID"),
            Some("requires organization_id"),
        );
    }
}

#[test]
fn tenancy() {
    let schema = format!(
        "CREATE TABLE asset_models (namespace_id UUID, id UUID, PRIMARY KEY (namespace_id, id), organization_namespace_id UUID, organization_id UUID); GRANT SELECT, INSERT, UPDATE, DELETE ON asset_models TO authenticated; ALTER TABLE asset_models ENABLE ROW LEVEL SECURITY; ALTER TABLE asset_models FORCE ROW LEVEL SECURITY; CREATE POLICY asset_models_blocked ON asset_models AS RESTRICTIVE FOR ALL TO authenticated USING ({BLOCKED}) WITH CHECK ({BLOCKED});"
    );
    check(OrganizationTenancy::default(), &schema, None);
    for (before, after, violation) in [
        ("ALTER TABLE asset_models ENABLE ROW LEVEL SECURITY;", "", "requires row-level security"),
        ("ALTER TABLE asset_models FORCE ROW LEVEL SECURITY;", "", "without forcing"),
        ("AS RESTRICTIVE", "AS PERMISSIVE", "restrictive _blocked policy"),
        (
            &format!(
                "asset_models_blocked ON asset_models AS RESTRICTIVE FOR ALL TO authenticated USING ({BLOCKED}) WITH CHECK ({BLOCKED})"
            ),
            &format!(
                "asset_models_blocked_select ON asset_models AS RESTRICTIVE FOR SELECT TO authenticated USING ({BLOCKED})"
            ),
            "restrictive _blocked policy for authenticated INSERT",
        ),
        ("TO authenticated USING", "TO unrelated USING", "restrictive _blocked policy"),
        ("asset_models_blocked", "different_policy", "restrictive _blocked policy"),
        (BLOCKED, "true", "restrictive _blocked policy"),
    ] {
        assert!(schema.contains(before), "{before}");
        check(OrganizationTenancy::default(), &schema.replace(before, after), Some(violation));
    }
    for (declaration, violation) in [
        ("organization_namespace_id UUID,", "requires organization_namespace_id"),
        (", organization_id UUID", "requires organization_id"),
    ] {
        let invalid = schema.replace(BLOCKED, "true").replace(declaration, "");
        check(OrganizationTenancy::default(), &invalid, Some(violation));
    }
    check(
        OrganizationTenancy::default(),
        "CREATE TABLE asset_models (namespace_id UUID, id UUID, PRIMARY KEY (namespace_id, id)); GRANT INSERT ON asset_models TO authenticated; ALTER TABLE asset_models ENABLE ROW LEVEL SECURITY; ALTER TABLE asset_models FORCE ROW LEVEL SECURITY;",
        Some("requires organization_namespace_id"),
    );
    check(
        OrganizationTenancy::default(),
        "CREATE TABLE slot_roles (id TEXT PRIMARY KEY); CREATE TABLE slot_role_pairs (parent_id TEXT REFERENCES slot_roles(id)); CREATE TABLE ownables (id UUID PRIMARY KEY);",
        None,
    );
    check(
        OrganizationTenancy::default(),
        &format!(
            "{schema} CREATE TABLE model_details (model_namespace_id UUID, model_id UUID, FOREIGN KEY (model_namespace_id, model_id) REFERENCES asset_models(namespace_id, id)); GRANT SELECT, INSERT ON model_details TO authenticated;"
        ),
        Some("requires organization_namespace_id"),
    );
}

/// Blocking holds per command `authenticated` is granted, through `FOR ALL` or
/// through one restrictive policy per command.
#[test]
fn tenancy_blocks_each_granted_command() {
    let split = format!(
        "CREATE TABLE asset_models (namespace_id UUID, id UUID, PRIMARY KEY (namespace_id, id), organization_namespace_id UUID, organization_id UUID); GRANT SELECT, INSERT, UPDATE ON asset_models TO authenticated; ALTER TABLE asset_models ENABLE ROW LEVEL SECURITY; ALTER TABLE asset_models FORCE ROW LEVEL SECURITY; CREATE POLICY asset_models_blocked_select ON asset_models AS RESTRICTIVE FOR SELECT TO authenticated USING ({BLOCKED}); CREATE POLICY asset_models_blocked_insert ON asset_models AS RESTRICTIVE FOR INSERT TO authenticated WITH CHECK ({BLOCKED}); CREATE POLICY asset_models_blocked_update ON asset_models AS RESTRICTIVE FOR UPDATE TO authenticated USING ({BLOCKED}) WITH CHECK ({BLOCKED});"
    );
    check(OrganizationTenancy::default(), &split, None);
    for (before, after, violation) in [
        ("UPDATE ON asset_models", "UPDATE, DELETE ON asset_models", "for authenticated DELETE"),
        (
            &format!("FOR INSERT TO authenticated WITH CHECK ({BLOCKED})"),
            &format!("FOR DELETE TO authenticated USING ({BLOCKED})"),
            "for authenticated INSERT",
        ),
        (
            &format!("FOR UPDATE TO authenticated USING ({BLOCKED}) WITH CHECK ({BLOCKED})"),
            &format!("FOR UPDATE TO authenticated USING ({BLOCKED})"),
            "for authenticated UPDATE",
        ),
        (
            &format!("FOR SELECT TO authenticated USING ({BLOCKED})"),
            "FOR SELECT TO authenticated USING (true)",
            "for authenticated SELECT",
        ),
        ("asset_models_blocked_insert", "asset_models_insert", "for authenticated INSERT"),
    ] {
        assert!(split.contains(before), "{before}");
        check(OrganizationTenancy::default(), &split.replace(before, after), Some(violation));
    }
    check(
        OrganizationTenancy::default(),
        &split.replace("GRANT SELECT, INSERT, UPDATE", "GRANT SELECT").replace(
            &format!("CREATE POLICY asset_models_blocked_insert ON asset_models AS RESTRICTIVE FOR INSERT TO authenticated WITH CHECK ({BLOCKED});"),
            "",
        ),
        None,
    );
}

/// A row without an organization is blocked by none, so the clause may name
/// that exception and no other.
#[test]
fn tenancy_lets_rows_without_an_organization_through() {
    for (blocked, violation) in [
        (format!("organization_id IS NULL OR {BLOCKED}"), None),
        (format!("((organization_id IS NULL) OR ({STORED_BLOCKED}))"), None),
        (format!("id IS NULL OR {BLOCKED}"), Some("restrictive _blocked policy")),
        (format!("organization_id IS NOT NULL OR {BLOCKED}"), Some("restrictive _blocked policy")),
        (format!("organization_id IS NULL AND {BLOCKED}"), Some("restrictive _blocked policy")),
        (
            format!("organization_id IS NULL OR true OR {BLOCKED}"),
            Some("restrictive _blocked policy"),
        ),
    ] {
        let schema = format!(
            "CREATE TABLE asset_models (namespace_id UUID, id UUID, PRIMARY KEY (namespace_id, id), organization_namespace_id UUID, organization_id UUID); GRANT SELECT, INSERT ON asset_models TO authenticated; ALTER TABLE asset_models ENABLE ROW LEVEL SECURITY; ALTER TABLE asset_models FORCE ROW LEVEL SECURITY; CREATE POLICY asset_models_blocked ON asset_models AS RESTRICTIVE FOR ALL TO authenticated USING ({blocked}) WITH CHECK ({blocked});"
        );
        check(OrganizationTenancy::default(), &schema, violation);
    }
}

const STORED_BLOCKED: &str = "NOT ((organization_namespace_id, organization_id) IN ( SELECT blocking_organizations.namespace_id,
    blocking_organizations.id
   FROM authz.blocking_organizations() blocking_organizations(namespace_id, id)))";

/// The `_blocked` clause PostgreSQL stores names every column of the call
/// through an alias in place of `*`.
#[test]
fn tenancy_reads_the_stored_blocked_clause() {
    let schema = format!(
        "CREATE TABLE asset_models (namespace_id UUID, id UUID, PRIMARY KEY (namespace_id, id), organization_namespace_id UUID, organization_id UUID); GRANT SELECT, INSERT, UPDATE, DELETE ON asset_models TO authenticated; ALTER TABLE asset_models ENABLE ROW LEVEL SECURITY; ALTER TABLE asset_models FORCE ROW LEVEL SECURITY; CREATE POLICY asset_models_blocked ON asset_models AS RESTRICTIVE FOR ALL TO authenticated USING ({STORED_BLOCKED}) WITH CHECK ({STORED_BLOCKED});"
    );
    check(OrganizationTenancy::default(), &schema, None);
    for (before, after) in [
        (
            "blocking_organizations.namespace_id,\n    blocking_organizations.id\n",
            "blocking_organizations.id,\n    blocking_organizations.namespace_id\n",
        ),
        ("blocking_organizations(namespace_id, id)", "blocking_organizations(id, namespace_id)"),
        ("authz.blocking_organizations()", "authz.caller_organizations()"),
        ("blocking_organizations() blocking", "blocking_organizations(1) blocking"),
        ("NOT (", "("),
        (
            "(organization_namespace_id, organization_id)",
            "(organization_id, organization_namespace_id)",
        ),
    ] {
        assert!(schema.contains(before), "{before}");
        check(
            OrganizationTenancy::default(),
            &schema.replace(before, after),
            Some("restrictive _blocked policy"),
        );
    }
}

/// A table `authenticated` may only read is maintained by the server, so it
/// needs no organization of its own, while one `authenticated` may write does.
#[test]
fn tenancy_spares_read_only_ledgers() {
    let ledger = format!(
        "CREATE TABLE asset_models (namespace_id UUID, id UUID, PRIMARY KEY (namespace_id, id), organization_namespace_id UUID, organization_id UUID); GRANT SELECT ON asset_models TO authenticated; ALTER TABLE asset_models ENABLE ROW LEVEL SECURITY; ALTER TABLE asset_models FORCE ROW LEVEL SECURITY; CREATE POLICY asset_models_blocked ON asset_models AS RESTRICTIVE FOR ALL TO authenticated USING ({BLOCKED}) WITH CHECK ({BLOCKED}); CREATE TABLE model_facts (model_namespace_id UUID, model_id UUID, FOREIGN KEY (model_namespace_id, model_id) REFERENCES asset_models(namespace_id, id)); GRANT SELECT ON model_facts TO authenticated; ALTER TABLE model_facts ENABLE ROW LEVEL SECURITY; ALTER TABLE model_facts FORCE ROW LEVEL SECURITY;"
    );
    check(OrganizationTenancy::default(), &ledger, None);
    check(
        OrganizationTenancy::default(),
        &ledger.replace("GRANT SELECT ON model_facts", "GRANT SELECT, DELETE ON model_facts"),
        Some("requires organization_namespace_id"),
    );
    check(
        OrganizationTenancy::default(),
        &ledger.replace("ALTER TABLE model_facts ENABLE ROW LEVEL SECURITY;", ""),
        Some("requires row-level security"),
    );
}

#[test]
fn metadata_examples() {
    let rules: Vec<Box<dyn TableRule<Database = PgDieselDatabase>>> = vec![
        Box::new(ProcedureDescendantNaming::default()),
        Box::new(ProcedureTemplateDescendantNaming::default()),
        Box::new(MatchingProcedureAndTemplateTables::default()),
        Box::new(TypedTemplateSubtype::default()),
        Box::new(TypedProcedureSubtype::default()),
        Box::new(OrganizationTenancy::default()),
        Box::new(QuantityUnits::default()),
    ];
    for rule in rules {
        let metadata = rule.metadata();
        assert_eq!(metadata.group.default_level(), Level::Deny);
        let good = parse(metadata.example.good);
        let bad = parse(metadata.example.bad);
        let mut constrainer = GenericConstrainer::default();
        constrainer.register_table_rule(rule);
        constrainer.validate_schema(&good).unwrap();
        let error = constrainer.validate_schema(&bad).unwrap_err().to_string();
        assert!(error.contains(metadata.name), "{error}");
    }
}

#[test]
fn roots_and_unrelated_tables_are_not_subtypes() {
    let schema = format!(
        "{ROOTS} CREATE TABLE unrelated (namespace_id UUID, id UUID, PRIMARY KEY (namespace_id, id), amount REAL);"
    );
    check(ProcedureDescendantNaming::default(), &schema, None);
    check(ProcedureTemplateDescendantNaming::default(), &schema, None);
    check(MatchingProcedureAndTemplateTables::default(), &schema, None);
    check(TypedTemplateSubtype::default(), &schema, None);
    check(TypedProcedureSubtype::default(), &schema, None);
    check(QuantityUnits::default(), &schema, None);
}

#[test]
fn unrelated_matching_name_is_not_a_subtype() {
    check(
        MatchingProcedureAndTemplateTables::default(),
        &format!(
            "{ROOTS} CREATE TABLE weighing_procedures (namespace_id UUID, id UUID, PRIMARY KEY (namespace_id, id), FOREIGN KEY (namespace_id, id) REFERENCES procedures(namespace_id, id)); CREATE TABLE weighing_procedure_templates (namespace_id UUID, id UUID, PRIMARY KEY (namespace_id, id));"
        ),
        Some("matching subtype table"),
    );
}

#[test]
fn slot_key_target_columns_are_ordered() {
    check(
        TypedTemplateSubtype::default(),
        &format!("{ROOTS}{SLOTS}{TEMPLATE}").replace(
            "procedure_template_slots(namespace_id, id, procedure_template_namespace_id, procedure_template_id, asset_model_namespace_id, asset_model_id, role_id, organization_namespace_id, organization_id)",
            "procedure_template_slots(procedure_template_namespace_id, procedure_template_id, namespace_id, id, asset_model_namespace_id, asset_model_id, role_id, organization_namespace_id, organization_id)",
        ),
        Some("slot ownership foreign key"),
    );
}

#[test]
fn status_key_target_columns_are_ordered() {
    check(
        TypedProcedureSubtype::default(),
        &format!("{ROOTS}{SLOTS}{TEMPLATE}{PROCEDURE}").replace(
            "procedures(namespace_id, id, procedure_template_namespace_id, procedure_template_id, status_id, organization_namespace_id, organization_id)",
            "procedures(procedure_template_namespace_id, procedure_template_id, namespace_id, id, status_id, organization_namespace_id, organization_id)",
        ),
        Some("status-copy foreign key"),
    );
}

#[test]
fn policy_requires_both_clauses() {
    let schema = "CREATE TABLE assets (namespace_id UUID, id UUID, PRIMARY KEY (namespace_id, id), organization_namespace_id UUID, organization_id UUID); GRANT SELECT, INSERT, UPDATE, DELETE ON assets TO authenticated; ALTER TABLE assets ENABLE ROW LEVEL SECURITY; ALTER TABLE assets FORCE ROW LEVEL SECURITY; CREATE POLICY assets_blocked ON assets AS RESTRICTIVE FOR ALL TO authenticated USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));";
    check(OrganizationTenancy::default(), schema, Some("restrictive _blocked policy"));
    check(
        OrganizationTenancy::default(),
        &schema.replace("USING", "WITH CHECK"),
        Some("restrictive _blocked policy"),
    );
}

#[test]
fn tenant_scope_terminates_on_unrelated_cycles() {
    check(
        OrganizationTenancy::default(),
        "CREATE TABLE first (namespace_id UUID, id UUID, PRIMARY KEY (namespace_id, id), second_namespace_id UUID, second_id UUID); CREATE TABLE second (namespace_id UUID, id UUID, PRIMARY KEY (namespace_id, id), first_namespace_id UUID, first_id UUID, FOREIGN KEY (first_namespace_id, first_id) REFERENCES first(namespace_id, id)); ALTER TABLE first ADD FOREIGN KEY (second_namespace_id, second_id) REFERENCES second(namespace_id, id);",
        None,
    );
}

#[test]
fn nested_model_namespace_names() {
    let schema = format!(
        "{ROOTS} CREATE TABLE asset_models (namespace_id UUID, id UUID, parent_model_namespace_id UUID, parent_model_id UUID, PRIMARY KEY (namespace_id, id), UNIQUE (namespace_id, id, parent_model_namespace_id, parent_model_id)); CREATE TABLE typed (namespace_id UUID, id UUID, tool_model_namespace_id UUID, tool_model_id UUID, family_model_namespace_id UUID, family_model_id UUID, PRIMARY KEY (namespace_id, id), FOREIGN KEY (namespace_id, id) REFERENCES procedure_templates(namespace_id, id), FOREIGN KEY (tool_model_namespace_id, tool_model_id, family_model_namespace_id, family_model_id) REFERENCES asset_models(namespace_id, id, parent_model_namespace_id, parent_model_id));"
    );
    let invalid = schema.replace("family_model_namespace_id", "family_namespace_id");
    for (schema, violation) in [(schema, false), (invalid, true)] {
        let database = parse(&schema);
        let mut constrainer = GenericConstrainer::default();
        constrainer.register_column_rule(Box::new(AssetModelColumnNaming::default()));
        if violation {
            let error = constrainer.validate_schema(&database).unwrap_err().to_string();
            assert!(error.contains("must end with _model_namespace_id"), "{error}");
        } else {
            constrainer.validate_schema(&database).unwrap();
        }
    }
}

/// The functions a `_blocked` clause calls, the two besides
/// `authz.blocking_organizations()` named only by clauses the rule refuses.
const AUTHZ: &str = "CREATE SCHEMA authz; CREATE FUNCTION authz.blocking_organizations() RETURNS TABLE (namespace_id UUID, id UUID) LANGUAGE sql AS $$ SELECT NULL::UUID, NULL::UUID $$; CREATE FUNCTION authz.blocking_organizations(INT) RETURNS TABLE (namespace_id UUID, id UUID) LANGUAGE sql AS $$ SELECT NULL::UUID, NULL::UUID $$; CREATE FUNCTION authz.caller_organizations() RETURNS TABLE (namespace_id UUID, id UUID) LANGUAGE sql AS $$ SELECT NULL::UUID, NULL::UUID $$;";

/// The public schema `sql` creates beside [`AUTHZ`].
fn parse(sql: &str) -> PgDieselDatabase {
    aps_test_image::fixture(&format!("{AUTHZ} {sql}"), &["public"])
}
