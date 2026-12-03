use std::sync::LazyLock;

use sqlparser::{dialect::PostgreSqlDialect, parser::Parser};

use super::*;

declare_rule!(
    OrganizationTenancy,
    "APS roots and tables referencing them transitively enable and force RLS. A table `app` may write carries `organization_namespace_id` and `organization_id`, and every command `app` holds on an organization-owned table passes a restrictive `_blocked` policy.",
    "organization_tenancy",
    "CREATE ROLE app; CREATE TABLE asset_models (namespace_id INT, id INT, PRIMARY KEY (namespace_id, id)); GRANT SELECT, INSERT ON asset_models TO app;",
    "CREATE ROLE app; CREATE TABLE asset_models (namespace_id INT, id INT, PRIMARY KEY (namespace_id, id), organization_namespace_id UUID, organization_id UUID); GRANT SELECT, INSERT ON asset_models TO app; ALTER TABLE asset_models ENABLE ROW LEVEL SECURITY; ALTER TABLE asset_models FORCE ROW LEVEL SECURITY; CREATE POLICY asset_models_blocked ON asset_models AS RESTRICTIVE FOR ALL TO app USING (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations()))) WITH CHECK (NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())));"
);

fn tenant_table<DB: DatabaseLike>(database: &DB, table: &DB::Table) -> Result<bool, LookupError> {
    let mut visited = vec![table];
    let mut index = 0;
    while let Some(current) = visited.get(index).copied() {
        if ["asset_models", "assets", PROCEDURES_TABLE_NAME, PROCEDURE_TEMPLATES_TABLE_NAME]
            .iter()
            .any(|name| named_root(current, name))
        {
            return Ok(true);
        }
        for foreign_key in current.foreign_keys(database)? {
            let parent = foreign_key.referenced_table(database)?;
            if !visited.contains(&parent) {
                visited.push(parent);
            }
        }
        index += 1;
    }
    Ok(false)
}

static BLOCKED_EXPRESSION: LazyLock<Expr> = LazyLock::new(|| {
    Parser::new(&PostgreSqlDialect {})
        .try_with_sql("NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations()))")
        .expect("Valid blocked policy expression")
        .parse_expr()
        .expect("Valid blocked policy expression")
});

/// The commands a row-level security policy can govern, with the suffix their
/// `_blocked` policy carries when it is written for that command alone.
const COMMANDS: [(CreatePolicyCommand, &str); 4] = [
    (CreatePolicyCommand::Select, "select"),
    (CreatePolicyCommand::Insert, "insert"),
    (CreatePolicyCommand::Update, "update"),
    (CreatePolicyCommand::Delete, "delete"),
];

/// Which of [`COMMANDS`] `app` holds on `table`, every one when the schema
/// declares no `app` role.
fn held_commands<DB: DatabaseLike>(
    database: &DB,
    table: &DB::Table,
) -> Result<[bool; 4], LookupError> {
    let Some(app) = database.role("app") else {
        return Ok([true; 4]);
    };
    let held = table.privileges(app, database)?;
    Ok([
        held.select.on_any_column(),
        held.insert.on_any_column(),
        held.update.on_any_column(),
        held.delete,
    ])
}

/// Whether a restrictive policy for `app` named `{table}_blocked` or
/// `{table}_blocked_{suffix}` applies the blocked expression to `command`.
fn blocks<DB: DatabaseLike>(
    database: &DB,
    table: &DB::Table,
    command: CreatePolicyCommand,
    suffix: &str,
) -> Result<bool, LookupError> {
    let shared_name = format!("{}_blocked", table.table_name());
    let command_name = format!("{shared_name}_{suffix}");
    for policy in table.policies(database)? {
        let all = policy.command() == CreatePolicyCommand::All;
        if !((all && policy.name() == shared_name)
            || (policy.command() == command && policy.name() == command_name))
            || policy.policy_type() != CreatePolicyType::Restrictive
            || !policy
                .roles(database)
                .any(|role| matches!(role, Owner::Ident(name) if name.value == "app"))
        {
            continue;
        }
        let using = policy.written_using(database)?;
        let check = policy.written_check(database)?;
        let blocked = |clause: Option<&Expr>| clause == Some(&*BLOCKED_EXPRESSION);
        let filters_rows = command != CreatePolicyCommand::Insert;
        let checks_rows =
            matches!(command, CreatePolicyCommand::Insert | CreatePolicyCommand::Update);
        if (!filters_rows || blocked(using)) && (!checks_rows || blocked(check)) {
            return Ok(true);
        }
    }
    Ok(false)
}

impl<DB: DatabaseLike> TableRule for OrganizationTenancy<DB> {
    type Database = DB;
    fn check_table(
        &self,
        database: &DB,
        table: &DB::Table,
        reporter: &mut Reporter<'_, DB>,
    ) -> Result<(), Interruption> {
        if !tenant_table(database, table)? {
            return Ok(());
        }
        let held = held_commands(database, table)?;
        let writable = held[1..].iter().any(|held| *held);
        let mut owned = true;
        for required in ["organization_namespace_id", "organization_id"] {
            if !has_column(database, table, required)? {
                owned = false;
                if writable {
                    reporter.table(
                        table,
                        format!("Tenant table app may write requires {required}."),
                        "Add the organization identity pair (organization_namespace_id, organization_id).".into(),
                    )?;
                }
            }
        }
        if !table.has_row_level_security(database)? {
            reporter.table(
                table,
                "Tenant table requires row-level security.".into(),
                "Enable row-level security on the table.".into(),
            )?;
        }
        sqlippy::rules::UnforcedRowLevelSecurity::<DB>::default()
            .check_table(database, table, reporter)?;
        if !owned {
            return Ok(());
        }
        for ((command, suffix), held) in COMMANDS.into_iter().zip(held) {
            if held && !blocks(database, table, command, suffix)? {
                reporter.table(
                    table,
                    format!("Tenant table requires the restrictive _blocked policy for app {command}."),
                    format!("Add {table_name}_blocked FOR ALL, or {table_name}_blocked_{suffix} FOR {command}, TO app with NOT ((organization_namespace_id, organization_id) IN (SELECT * FROM authz.blocking_organizations())) as its USING and WITH CHECK where the command has them.", table_name = table.table_name()),
                )?;
            }
        }
        Ok(())
    }
}
