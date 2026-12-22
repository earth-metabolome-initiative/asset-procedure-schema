//! Generates restrictive scope policies for APS tables.

use core::fmt::Write as _;
use std::{
    collections::{BTreeSet, HashSet},
    fs, io,
    path::{Path, PathBuf},
};

use sql_traits::{
    errors::LookupError,
    prelude::ParserDB,
    traits::{DatabaseLike, ForeignKeyLike, TableLike},
};
use sqlparser::dialect::PostgreSqlDialect;

const SLICE: &str = "sql/zz-scope-policies/up.sql";

/// Why the scope slice cannot be checked or written.
#[derive(Debug, thiserror::Error)]
pub(crate) enum ScopePolicyError {
    /// A source or the slice cannot be read or written.
    #[error(transparent)]
    Io(#[from] io::Error),
    /// The sources do not parse.
    #[error(transparent)]
    Schema(#[from] sql_traits::errors::Error),
    /// A table, key or grant of the sources cannot be resolved.
    #[error(transparent)]
    Lookup(#[from] LookupError),
    /// The sources create no role of this name.
    #[error("missing {0} role")]
    MissingRole(&'static str),
    /// The slice differs from the policies the sources generate.
    #[error(
        "scope policies are stale. Run cargo run --release --locked -p builder -- --write-scope-policies from builder/"
    )]
    Stale,
}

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

/// Collects source slices without the generated policies.
fn sources(directory: &Path, destination: &Path, paths: &mut Vec<PathBuf>) -> io::Result<()> {
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        let path = entry.path();
        if entry.file_type()?.is_dir() {
            sources(&path, destination, paths)?;
        } else if entry.file_name() == "up.sql" && path != destination {
            paths.push(path);
        }
    }
    Ok(())
}

/// Checks the scope slice or writes it when `write` is set.
///
/// # Errors
///
/// Returns an error when source loading or policy generation fails, or when
/// the slice is stale and `write` is not set.
pub(crate) fn update(root: &Path, write: bool) -> Result<(), ScopePolicyError> {
    let destination = root.join(SLICE);
    let connetto_cluster = root.join("connetto-schema/cluster");
    let connetto_schema = root.join("connetto-schema/sql");
    let connetto = ParserDB::from_paths(
        &PostgreSqlDialect {},
        &[connetto_cluster.as_path(), connetto_schema.as_path()],
    )?;
    let connetto_tables = connetto.tables().map(|table| table.table_name()).collect::<HashSet<_>>();
    let mut paths = vec![connetto_cluster, root.join("cluster"), connetto_schema];
    sources(&root.join("sql"), &destination, &mut paths)?;
    paths.sort_unstable();
    let paths = paths.iter().map(PathBuf::as_path).collect::<Vec<_>>();
    let database = ParserDB::from_paths(&PostgreSqlDialect {}, &paths)?;
    let mut tables = Vec::new();
    for table in database.tables() {
        if !connetto_tables.contains(table.table_name())
            && table.has_row_level_security(&database)?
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
        let bot_privileges = table.privileges(bot, &database)?;
        let delegated_privileges = table.privileges(delegated, &database)?;
        let mut insert_targets = BTreeSet::new();
        let mut update_targets = BTreeSet::new();
        for key in table.foreign_keys(&database)? {
            let target = key.referenced_table(&database)?.table_name();
            if target == table.table_name() {
                continue;
            }
            // User performers are pinned to the caller's own visible user row.
            if table.table_name() == "procedures" && target == "users" {
                continue;
            }
            for column in key.host_columns(&database)? {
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
    if write {
        fs::create_dir_all(root.join("sql/zz-scope-policies"))?;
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
    use std::fs;

    use tempfile::TempDir;

    use super::{LONGEST_SUFFIX, SLICE, ScopePolicyError, policy_prefix, update};

    const FIXTURE: [(&str, &str); 6] = [
        (
            "connetto-schema/cluster/roles.sql",
            "CREATE ROLE bot_installation NOLOGIN;\nCREATE ROLE delegated NOLOGIN;\n",
        ),
        (
            "connetto-schema/sql/001-users/up.sql",
            "CREATE TABLE users (id INT PRIMARY KEY);
ALTER TABLE users ENABLE ROW LEVEL SECURITY;
GRANT SELECT, INSERT ON users TO delegated;
",
        ),
        ("cluster/roles.sql", "CREATE ROLE aps_writer NOLOGIN BYPASSRLS;\n"),
        (
            "sql/001-tables/up.sql",
            "CREATE TABLE projects (id INT PRIMARY KEY);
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
",
        ),
        ("sql/001-tables/down.sql", "DROP TABLE projects;\n"),
        (
            "sql/002-notes/up.sql",
            "CREATE TABLE notes (id INT PRIMARY KEY, project_id INT REFERENCES projects (id));
GRANT INSERT ON notes TO delegated;
",
        ),
    ];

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

    /// A schema root holding the files of [`FIXTURE`].
    fn fixture() -> TempDir {
        let root = TempDir::new().expect("temporary schema root");
        for (path, sql) in FIXTURE {
            let path = root.path().join(path);
            fs::create_dir_all(path.parent().expect("a file below the root"))
                .expect("fixture directory");
            fs::write(path, sql).expect("fixture file");
        }
        root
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
        let root = fixture();
        update(root.path(), true).expect("written policies");
        assert_eq!(fs::read_to_string(root.path().join(SLICE)).expect("policy slice"), EXPECTED);
    }

    #[test]
    fn the_check_refuses_a_missing_or_edited_slice() {
        let root = fixture();
        assert!(matches!(update(root.path(), false), Err(ScopePolicyError::Stale)));
        update(root.path(), true).expect("written policies");
        update(root.path(), false).expect("current policies");
        fs::write(root.path().join(SLICE), format!("{EXPECTED}\n")).expect("edited slice");
        assert!(matches!(update(root.path(), false), Err(ScopePolicyError::Stale)));
    }

    #[test]
    fn a_schema_without_the_caller_roles_is_refused() {
        let root = fixture();
        fs::write(
            root.path().join("connetto-schema/cluster/roles.sql"),
            "CREATE ROLE delegated;\n",
        )
        .expect("roles without bot_installation");
        let tables = FIXTURE[3].1.replace("bot_installation, ", "").replace(
            "GRANT UPDATE (instrument_id), DELETE ON procedures TO bot_installation;\n",
            "",
        );
        fs::write(root.path().join(FIXTURE[3].0), tables).expect("grants without bot_installation");
        assert!(matches!(
            update(root.path(), true),
            Err(ScopePolicyError::MissingRole("bot_installation"))
        ));
    }
}
