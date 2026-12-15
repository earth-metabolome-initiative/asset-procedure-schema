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
/// Returns an error when source loading, policy generation or the slice check
/// fails.
pub(crate) fn update(root: &Path, write: bool) -> io::Result<()> {
    let destination = root.join(SLICE);
    let connetto_cluster = root.join("connetto-schema/cluster");
    let layer_roles = root.join("connetto-schema/layers/connetto/roles.sql");
    let mut connetto_paths =
        vec![connetto_cluster.clone(), layer_roles.clone(), root.join("connetto-schema/sql")];
    connetto_paths.extend(crate::gate::layer_slices(root));
    let connetto = ParserDB::from_paths::<PostgreSqlDialect>(
        &connetto_paths.iter().map(PathBuf::as_path).collect::<Vec<_>>(),
    )
    .map_err(io::Error::other)?;
    let connetto_tables = connetto.tables().map(|table| table.table_name()).collect::<HashSet<_>>();
    let mut aps = Vec::new();
    sources(&root.join("sql"), &destination, &mut aps)?;
    aps.sort_unstable();
    let mut paths = vec![connetto_cluster, layer_roles, root.join("cluster")];
    paths.extend(connetto_paths.into_iter().skip(2));
    paths.extend(aps);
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
    use super::{LONGEST_SUFFIX, policy_prefix};

    #[test]
    fn policy_identifiers_fit_postgres() {
        for table in [
            "procedures",
            "commercial_personal_protective_equipment_models",
            "commercial_personal_protective_equipment_modèles",
        ] {
            let prefix = policy_prefix(table);
            assert!(prefix.len() + LONGEST_SUFFIX.len() <= 63);
            assert!(table.starts_with(prefix));
        }
        assert_eq!(policy_prefix("procedures"), "procedures");
    }
}
