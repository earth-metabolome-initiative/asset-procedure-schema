//! The replica keeps the server's tables to the server's deliveries.

use aps_test_utils::{CallerKind, Replica};
use diesel::{RunQueryDsl, sql_query};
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
fn users_arrive_only_from_the_server() {
    for kind in [CallerKind::Authenticated, CallerKind::BotInstallation, CallerKind::Delegated] {
        let mut replica = Replica::for_kind(kind);
        let user = Uuid::new_v4();
        replica.act_as(Some(user));
        assert!(replica.write(|connection| insert_user(connection, user)).is_err());
        replica.deliver(|connection| insert_user(connection, user)).expect("delivered user");
    }
}
