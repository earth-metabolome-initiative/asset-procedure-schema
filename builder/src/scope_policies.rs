//! Generates restrictive scope policies for APS tables.

use core::fmt::Write as _;
use std::{
    collections::{BTreeSet, HashSet},
    fs, io,
    path::Path,
};

use pg_diesel::PgDieselDatabase;
use sql_traits::{
    errors::LookupError,
    traits::{DatabaseLike, ForeignKeyLike, TableLike},
};

pub(crate) const SLICE: &str = "sql/zz-scope-policies/up.sql";

/// Why the scope slice cannot be checked or written.
#[derive(Debug, thiserror::Error)]
pub(crate) enum ScopePolicyError {
    /// The slice cannot be read or written.
    #[error(transparent)]
    Io(#[from] io::Error),
    /// A table, key or grant of the schema cannot be resolved.
    #[error(transparent)]
    Lookup(#[from] LookupError),
    /// The cluster holds no role of this name.
    #[error("missing {0} role")]
    MissingRole(&'static str),
    /// The slice differs from the policies the schema generates.
    #[error(
        "scope policies are stale. Run cargo run --release --locked -p builder -- --write-scope-policies from builder/"
    )]
    Stale,
}

/// Tables the write guards of `table` read as their owner, whose read scope
/// the insert and update policies of `table` require as a foreign key target's.
struct GuardReads {
    table: &'static str,
    insert: &'static [&'static str],
    update: &'static [&'static str],
}

const CALL_BINDING_GUARD_READS: &[&str] = &[
    "declaration_choices",
    "procedure_template_step_alternatives",
    "procedure_template_steps",
    "procedure_template_variables",
    "slot_role_pairs",
    "value_declarations",
];

const GUARD_READS: [GuardReads; 7] = [
    GuardReads {
        table: "procedure_templates",
        insert: &["table_name_ancestors"],
        update: &[
            "asset_model_ancestors",
            "catalog_function_parameters",
            "catalog_functions",
            "declaration_choices",
            "procedure_template_argument_values",
            "procedure_template_call_bindings",
            "procedure_template_constraint_argument_values",
            "procedure_template_constraint_arguments",
            "procedure_template_constraints",
            "procedure_template_derived_arguments",
            "procedure_template_derived_variables",
            "procedure_template_origin_condition_arguments",
            "procedure_template_origin_condition_values",
            "procedure_template_origin_conditions",
            "procedure_template_origin_requirements",
            "procedure_template_parameters",
            "procedure_template_property_variables",
            "procedure_template_rule_number_pairs",
            "procedure_template_rule_reads",
            "procedure_template_rules",
            "procedure_template_slot_bindings",
            "procedure_template_slots",
            "procedure_template_statements",
            "procedure_template_step_alternatives",
            "procedure_template_step_edges",
            "procedure_template_step_time_limits",
            "procedure_template_steps",
            "procedure_template_variables",
            "slot_role_pairs",
            "step_cases",
            "table_name_ancestors",
            "value_declarations",
            "values",
        ],
    },
    GuardReads {
        table: "procedure_template_call_bindings",
        insert: CALL_BINDING_GUARD_READS,
        update: CALL_BINDING_GUARD_READS,
    },
    GuardReads {
        table: "procedure_template_property_variables",
        insert: &[
            "asset_model_ancestors",
            "model_property_declarations",
            "procedure_template_variables",
            "value_declarations",
        ],
        update: &[],
    },
    GuardReads {
        table: "procedure_template_origin_requirements",
        insert: &["procedure_template_variables", "value_declarations"],
        update: &[],
    },
    GuardReads {
        table: "procedure_template_origin_conditions",
        insert: &["catalog_functions"],
        update: &[],
    },
    GuardReads {
        table: "procedure_template_origin_condition_arguments",
        insert: &[
            "catalog_function_parameters",
            "procedure_template_origin_conditions",
            "procedure_templates",
            "value_declarations",
        ],
        update: &[],
    },
    GuardReads {
        table: "values",
        insert: &[
            "asset_property_values",
            "declaration_choices",
            "model_property_values",
            "procedure_template_argument_values",
            "procedure_template_constraint_argument_values",
            "procedure_template_origin_condition_values",
            "procedure_values",
        ],
        update: &["declaration_choices"],
    },
];

/// The longest suffix a generated policy name carries after its prefix.
const LONGEST_SUFFIX: &str = "_scope_insert";

/// Keeps policy names within PostgreSQL's identifier limit.
fn policy_prefix(table: &str) -> &str {
    let mut end = table.len().min(63 - LONGEST_SUFFIX.len());
    while !table.is_char_boundary(end) {
        end -= 1;
    }
    &table[..end]
}

/// The restrictive scope policies of every table of `database` with
/// row-level security outside `connetto_tables`.
///
/// # Errors
///
/// Returns an error when a caller role is missing or a table, key or grant
/// cannot be resolved.
pub(crate) fn policies(
    database: &PgDieselDatabase,
    connetto_tables: &HashSet<String>,
) -> Result<String, ScopePolicyError> {
    let mut tables = Vec::new();
    for table in database.tables() {
        if !connetto_tables.contains(table.table_name())
            && table.has_row_level_security(database)?
        {
            tables.push(table);
        }
    }
    tables.sort_unstable_by(|left, right| left.table_name().cmp(right.table_name()));
    let mut policies = String::new();
    let bot = database
        .role("bot_installation")
        .ok_or(ScopePolicyError::MissingRole("bot_installation"))?;
    let delegated = database.role("delegated").ok_or(ScopePolicyError::MissingRole("delegated"))?;
    for table in tables {
        let bot_privileges = table.privileges(bot, database)?;
        let delegated_privileges = table.privileges(delegated, database)?;
        let mut insert_targets = BTreeSet::new();
        let mut update_targets = BTreeSet::new();
        for guard in GUARD_READS.iter().filter(|guard| guard.table == table.table_name()) {
            insert_targets.extend(guard.insert.iter().copied());
            update_targets.extend(guard.update.iter().copied());
        }
        for key in table.foreign_keys(database)? {
            let target = key.referenced_table(database)?.table_name();
            if target == table.table_name() {
                continue;
            }
            // User performers are pinned to the caller's own visible user row.
            if table.table_name() == "procedures" && target == "users" {
                continue;
            }
            for column in key.host_columns(database)? {
                if bot_privileges.insert.on_column(column)
                    || delegated_privileges.insert.on_column(column)
                {
                    insert_targets.insert(target);
                }
                if bot_privileges.update.on_column(column)
                    || delegated_privileges.update.on_column(column)
                {
                    update_targets.insert(target);
                }
            }
        }
        let mut insert_reads = String::new();
        let mut update_reads = String::new();
        for (targets, checks) in
            [(&insert_targets, &mut insert_reads), (&update_targets, &mut update_reads)]
        {
            for target in targets {
                write!(
                    checks,
                    "\n    AND (SELECT authz.scope_allows('{target}', 'read'::authz.list_verb))"
                )
                .expect("writing a string succeeds");
            }
        }
        let table = table.table_name();
        let prefix = policy_prefix(table);
        if !policies.is_empty() {
            policies.push('\n');
        }
        write!(
            policies,
            "CREATE POLICY {prefix}_scope_read ON {table} AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('{table}', 'read'::authz.list_verb)));

CREATE POLICY {prefix}_scope_insert ON {table} AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('{table}', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('{table}', 'read'::authz.list_verb)){insert_reads});

CREATE POLICY {prefix}_scope_update ON {table} AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('{table}', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('{table}', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('{table}', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('{table}', 'read'::authz.list_verb)){update_reads});
"
        )
        .expect("writing a string succeeds");
        if bot_privileges.delete || delegated_privileges.delete {
            write!(
                policies,
                "
CREATE POLICY {prefix}_scope_delete ON {table} AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('{table}', 'delete'::authz.list_verb))
    AND (SELECT authz.scope_allows('{table}', 'read'::authz.list_verb)));
"
            )
            .expect("writing a string succeeds");
        }
    }
    Ok(policies)
}

/// Checks the scope slice under the repository `root` against `policies`,
/// or writes them there when `write` is set.
///
/// # Errors
///
/// Returns an error when the slice cannot be read or written, or when it
/// differs from `policies` and `write` is not set.
pub(crate) fn update(root: &Path, policies: &str, write: bool) -> Result<(), ScopePolicyError> {
    let destination = root.join(SLICE);
    if write {
        fs::create_dir_all(destination.parent().expect("the slice lies in a directory"))?;
        fs::write(destination, policies)?;
        return Ok(());
    }
    let current = match fs::read_to_string(destination) {
        Ok(current) => current,
        Err(error) if error.kind() == io::ErrorKind::NotFound => String::new(),
        Err(error) => return Err(error.into()),
    };
    if current == policies { Ok(()) } else { Err(ScopePolicyError::Stale) }
}

#[cfg(test)]
mod tests {
    use std::{collections::HashSet, fs};

    use tempfile::TempDir;

    use super::{
        GUARD_READS, LONGEST_SUFFIX, SLICE, ScopePolicyError, policies, policy_prefix, update,
    };
    use crate::gate::fixture;

    const ROLES: &str = "CREATE ROLE bot_installation NOLOGIN;
CREATE ROLE delegated NOLOGIN;
CREATE ROLE aps_writer NOLOGIN BYPASSRLS;
";

    const CONNETTO: &str = "CREATE TABLE users (id INT PRIMARY KEY);
ALTER TABLE users ENABLE ROW LEVEL SECURITY;
GRANT SELECT, INSERT ON users TO delegated;
";

    const APS: &str = "CREATE TABLE projects (id INT PRIMARY KEY);
ALTER TABLE projects ENABLE ROW LEVEL SECURITY;
GRANT SELECT ON projects TO bot_installation, delegated;
CREATE TABLE instruments (id INT PRIMARY KEY, owner_id INT REFERENCES users (id));
ALTER TABLE instruments ENABLE ROW LEVEL SECURITY;
GRANT INSERT (id, owner_id) ON instruments TO delegated;
CREATE TABLE procedures (
    id INT PRIMARY KEY,
    parent_id INT REFERENCES procedures (id),
    performer_id INT REFERENCES users (id),
    project_id INT REFERENCES projects (id),
    instrument_id INT REFERENCES instruments (id)
);
ALTER TABLE procedures ENABLE ROW LEVEL SECURITY;
GRANT INSERT (id, parent_id, performer_id, project_id) ON procedures TO delegated;
GRANT UPDATE (instrument_id), DELETE ON procedures TO bot_installation;
CREATE TABLE notes (id INT PRIMARY KEY, project_id INT REFERENCES projects (id));
GRANT INSERT ON notes TO delegated;
";

    const EXPECTED: &str = r#"CREATE POLICY instruments_scope_read ON instruments AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('instruments', 'read'::authz.list_verb)));

CREATE POLICY instruments_scope_insert ON instruments AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('instruments', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('instruments', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('users', 'read'::authz.list_verb)));

CREATE POLICY instruments_scope_update ON instruments AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('instruments', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('instruments', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('instruments', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('instruments', 'read'::authz.list_verb)));

CREATE POLICY procedures_scope_read ON procedures AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedures', 'read'::authz.list_verb)));

CREATE POLICY procedures_scope_insert ON procedures AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('procedures', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedures', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('projects', 'read'::authz.list_verb)));

CREATE POLICY procedures_scope_update ON procedures AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedures', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedures', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('procedures', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedures', 'read'::authz.list_verb))
    AND (SELECT authz.scope_allows('instruments', 'read'::authz.list_verb)));

CREATE POLICY procedures_scope_delete ON procedures AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('procedures', 'delete'::authz.list_verb))
    AND (SELECT authz.scope_allows('procedures', 'read'::authz.list_verb)));

CREATE POLICY projects_scope_read ON projects AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('projects', 'read'::authz.list_verb)));

CREATE POLICY projects_scope_insert ON projects AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.scope_allows('projects', 'insert'::authz.list_verb))
    AND (SELECT authz.scope_allows('projects', 'read'::authz.list_verb)));

CREATE POLICY projects_scope_update ON projects AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.scope_allows('projects', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('projects', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.scope_allows('projects', 'update'::authz.list_verb))
    AND (SELECT authz.scope_allows('projects', 'read'::authz.list_verb)));
"#;

    /// The tables connetto-schema declares in the fixture.
    fn connetto_tables() -> HashSet<String> {
        HashSet::from(["users".to_owned()])
    }

    #[test]
    fn policy_identifiers_fit_postgres() {
        let split = format!("{}è_models", "a".repeat(63 - LONGEST_SUFFIX.len() - 1));
        for table in [
            "procedures",
            "commercial_personal_protective_equipment_models",
            "commercial_personal_protective_equipment_modèles",
            split.as_str(),
        ] {
            let prefix = policy_prefix(table);
            assert!(prefix.len() + LONGEST_SUFFIX.len() <= 63);
            assert!(table.starts_with(prefix));
        }
        assert_eq!(policy_prefix("procedures"), "procedures");
        assert_eq!(policy_prefix(&split), "a".repeat(63 - LONGEST_SUFFIX.len() - 1));
    }

    #[test]
    fn written_policies_restrict_each_aps_table_with_row_level_security() {
        let database = fixture(&format!("{ROLES}{CONNETTO}{APS}"));
        let policies = policies(&database, &connetto_tables()).expect("generated policies");
        assert_eq!(policies, EXPECTED);
        let root = TempDir::new().expect("temporary schema root");
        update(root.path(), &policies, true).expect("written policies");
        assert_eq!(fs::read_to_string(root.path().join(SLICE)).expect("policy slice"), EXPECTED);
    }

    #[test]
    fn writes_on_a_guarded_table_require_the_read_scope_of_what_its_guard_reads() {
        assert!(GUARD_READS[0].update.contains(&"procedure_template_rules"));
        for guard in &GUARD_READS {
            let guarded = guard.table;
            let database = fixture(&format!(
                "{ROLES}{CONNETTO}CREATE TABLE {guarded} (id INT PRIMARY KEY);
ALTER TABLE {guarded} ENABLE ROW LEVEL SECURITY;
GRANT SELECT, INSERT, UPDATE ON {guarded} TO delegated;
"
            ));
            let policies = policies(&database, &connetto_tables()).expect("generated policies");
            for (verb, targets) in [("insert", guard.insert), ("update", guard.update)] {
                let mut sorted = targets.to_vec();
                sorted.sort_unstable();
                let reads: String = sorted
                    .iter()
                    .map(|target| {
                        format!(
                            "\n    AND (SELECT authz.scope_allows('{target}', 'read'::authz.list_verb))"
                        )
                    })
                    .collect();
                assert!(
                    policies.contains(&format!(
                        "WITH CHECK ((SELECT authz.scope_allows('{guarded}', '{verb}'::authz.list_verb))\n    AND (SELECT authz.scope_allows('{guarded}', 'read'::authz.list_verb)){reads});"
                    )),
                    "{policies}"
                );
            }
        }
    }

    #[test]
    fn the_check_refuses_a_missing_or_edited_slice() {
        let root = TempDir::new().expect("temporary schema root");
        assert!(matches!(update(root.path(), EXPECTED, false), Err(ScopePolicyError::Stale)));
        update(root.path(), EXPECTED, true).expect("written policies");
        update(root.path(), EXPECTED, false).expect("current policies");
        fs::write(root.path().join(SLICE), format!("{EXPECTED}\n")).expect("edited slice");
        assert!(matches!(update(root.path(), EXPECTED, false), Err(ScopePolicyError::Stale)));
    }

    #[test]
    fn a_schema_without_the_caller_roles_is_refused() {
        let roles = ROLES.replace("CREATE ROLE bot_installation NOLOGIN;\n", "");
        let tables = APS.replace("bot_installation, ", "").replace(
            "GRANT UPDATE (instrument_id), DELETE ON procedures TO bot_installation;\n",
            "",
        );
        let database = fixture(&format!("{roles}{CONNETTO}{tables}"));
        assert!(matches!(
            policies(&database, &connetto_tables()),
            Err(ScopePolicyError::MissingRole("bot_installation"))
        ));
    }
}
