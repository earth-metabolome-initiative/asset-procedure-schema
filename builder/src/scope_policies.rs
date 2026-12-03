//! Generates restrictive scope policies for APS tables.

use core::fmt::Write as _;
use std::{
    collections::{BTreeSet, HashSet},
    fs, io,
    path::{Path, PathBuf},
};

use sql_traits::{
    prelude::ParserDB,
    traits::{DatabaseLike, ForeignKeyLike, TableLike},
};
use sqlparser::dialect::PostgreSqlDialect;

const SLICE: &str = "sql/zz-scope-policies/up.sql";

/// Keeps policy names within PostgreSQL's identifier limit.
fn policy_prefix(table: &str) -> &str {
    let mut end = table.len().min(63 - "_delegated_consent".len());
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
/// Returns an error when source loading, policy generation or the slice check
/// fails.
pub(crate) fn update(root: &Path, write: bool) -> io::Result<()> {
    let destination = root.join(SLICE);
    let connetto_cluster = root.join("connetto-schema/cluster");
    let connetto_schema = root.join("connetto-schema/sql");
    let connetto = ParserDB::from_paths::<PostgreSqlDialect>(&[
        connetto_cluster.as_path(),
        connetto_schema.as_path(),
    ])
    .map_err(io::Error::other)?;
    let connetto_tables = connetto.tables().map(|table| table.table_name()).collect::<HashSet<_>>();
    let mut paths = vec![connetto_cluster, root.join("cluster"), connetto_schema];
    sources(&root.join("sql"), &destination, &mut paths)?;
    paths.sort_unstable();
    let paths = paths.iter().map(PathBuf::as_path).collect::<Vec<_>>();
    let database = ParserDB::from_paths::<PostgreSqlDialect>(&paths).map_err(io::Error::other)?;
    let mut tables = Vec::new();
    for table in database.tables() {
        if !connetto_tables.contains(table.table_name())
            && table.has_row_level_security(&database).map_err(io::Error::other)?
        {
            tables.push(table);
        }
    }
    tables.sort_unstable_by(|left, right| left.table_name().cmp(right.table_name()));
    let mut policies = String::new();
    let bot = database
        .role("bot_installation")
        .ok_or_else(|| io::Error::other("missing bot_installation role"))?;
    let delegated =
        database.role("delegated").ok_or_else(|| io::Error::other("missing delegated role"))?;
    for table in tables {
        let bot_privileges = table.privileges(bot, &database).map_err(io::Error::other)?;
        let delegated_privileges =
            table.privileges(delegated, &database).map_err(io::Error::other)?;
        let mut insert_targets = BTreeSet::new();
        let mut update_targets = BTreeSet::new();
        for key in table.foreign_keys(&database).map_err(io::Error::other)? {
            let target = key.referenced_table(&database).map_err(io::Error::other)?.table_name();
            if target == table.table_name() {
                continue;
            }
            // User performers are pinned to the caller's own visible user row.
            if table.table_name() == "procedures" && target == "users" {
                continue;
            }
            for column in key.host_columns(&database).map_err(io::Error::other)? {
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
                    "\n    AND (SELECT authz.list_allows('{target}', 'read'::authz.list_verb))"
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
            "CREATE POLICY {prefix}_bot_block ON {table} AS RESTRICTIVE FOR ALL TO bot_installation, delegated
  USING ((SELECT authz.app_unblocked()))
  WITH CHECK ((SELECT authz.app_unblocked()));

CREATE POLICY {prefix}_delegated_consent ON {table} AS RESTRICTIVE FOR ALL TO delegated
  USING ((SELECT authz.has_live_consent()))
  WITH CHECK ((SELECT authz.has_live_consent()));

CREATE POLICY {prefix}_bot_read ON {table} AS RESTRICTIVE FOR SELECT TO bot_installation, delegated
  USING ((SELECT authz.list_allows('{table}', 'read'::authz.list_verb)));

CREATE POLICY {prefix}_bot_insert ON {table} AS RESTRICTIVE FOR INSERT TO bot_installation, delegated
  WITH CHECK ((SELECT authz.list_allows('{table}', 'insert'::authz.list_verb))
    AND (SELECT authz.list_allows('{table}', 'read'::authz.list_verb)){insert_reads});

CREATE POLICY {prefix}_bot_update ON {table} AS RESTRICTIVE FOR UPDATE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('{table}', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('{table}', 'read'::authz.list_verb)))
  WITH CHECK ((SELECT authz.list_allows('{table}', 'update'::authz.list_verb))
    AND (SELECT authz.list_allows('{table}', 'read'::authz.list_verb)){update_reads});
"
        )
        .expect("writing a string succeeds");
        if bot_privileges.delete || delegated_privileges.delete {
            write!(
                policies,
                "
CREATE POLICY {prefix}_bot_delete ON {table} AS RESTRICTIVE FOR DELETE TO bot_installation, delegated
  USING ((SELECT authz.list_allows('{table}', 'delete'::authz.list_verb))
    AND (SELECT authz.list_allows('{table}', 'read'::authz.list_verb)));
"
            )
            .expect("writing a string succeeds");
        }
    }
    if write {
        fs::create_dir_all(root.join("sql/zz-scope-policies"))?;
        fs::write(destination, policies)
    } else {
        let current = match fs::read_to_string(destination) {
            Ok(current) => current,
            Err(error) if error.kind() == io::ErrorKind::NotFound => String::new(),
            Err(error) => return Err(error),
        };
        if current == policies {
            Ok(())
        } else {
            Err(io::Error::other(
                "scope policies are stale. Run cargo run --release --locked -p builder -- --write-scope-policies from builder/",
            ))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::policy_prefix;

    #[test]
    fn policy_identifiers_fit_postgres() {
        for table in [
            "procedures",
            "commercial_personal_protective_equipment_models",
            "commercial_personal_protective_equipment_modèles",
        ] {
            let prefix = policy_prefix(table);
            assert!(prefix.len() + "_delegated_consent".len() <= 63);
            assert!(table.starts_with(prefix));
        }
        assert_eq!(policy_prefix("procedures"), "procedures");
    }
}
