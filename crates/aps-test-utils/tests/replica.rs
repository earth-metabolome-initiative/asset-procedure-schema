//! The replica keeps the server's tables to the server's deliveries.

use aps_test_utils::{CallerKind, Replica};
use aps_users::{agent_consents, installation_optional_tables};
use diesel::{QueryDsl, RunQueryDsl, sql_query};
use rosetta_uuid::{Uuid, diesel_impls::Uuid as UuidSql};

/// Inserts the row of a new user owning a fresh namespace.
fn insert_user(connection: &mut diesel::SqliteConnection, id: Uuid) -> diesel::QueryResult<()> {
    sql_query("INSERT INTO users (id, owned_namespace_id) VALUES (?, ?)")
        .bind::<UuidSql, _>(id)
        .bind::<UuidSql, _>(Uuid::new_v4())
        .execute(connection)?;
    Ok(())
}

#[test]
fn a_replica_reads_what_its_role_may() {
    for (kind, reads_consents, reads_optional_tables) in [
        (CallerKind::Authenticated, true, true),
        (CallerKind::BotInstallation, false, true),
        (CallerKind::Delegated, true, false),
    ] {
        let mut replica = Replica::for_kind(kind);
        // A delivery lifts the role's refusals only while it runs.
        replica
            .deliver(|connection| {
                agent_consents::table.count().get_result::<i64>(connection)?;
                installation_optional_tables::table.count().get_result::<i64>(connection)
            })
            .expect("delivery");
        let consents = agent_consents::table.count().get_result::<i64>(replica.connection());
        assert_eq!(consents.is_ok(), reads_consents, "{kind:?}: {consents:?}");
        let optional_tables =
            installation_optional_tables::table.count().get_result::<i64>(replica.connection());
        assert_eq!(optional_tables.is_ok(), reads_optional_tables, "{kind:?}: {optional_tables:?}");
    }
}

#[test]
fn users_arrive_only_from_the_server() {
    for kind in [CallerKind::Authenticated, CallerKind::BotInstallation, CallerKind::Delegated] {
        let mut replica = Replica::for_kind(kind);
        let user = Uuid::new_v4();
        replica.act_as(Some(user));
        assert!(replica.write(|connection| insert_user(connection, user)).is_err());
        replica.deliver(|connection| insert_user(connection, user)).expect("delivered user");
    }
}
