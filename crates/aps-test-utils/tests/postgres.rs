//! The fixtures leave the same rows on PostgreSQL, where the server's
//! triggers run, as on the replica. `tests/run.sh` prepares the database and
//! names it in `APS_POSTGRES_URL`.

use aps::user_grants;
use aps_authz_role::Role;
use aps_test_utils::Tenant;
use diesel::{Connection, ExpressionMethods, PgConnection, QueryDsl, RunQueryDsl};

/// A connection to the database `tests/run.sh` prepares.
fn connection() -> PgConnection {
    let url = std::env::var("APS_POSTGRES_URL")
        .expect("APS_POSTGRES_URL names the database tests/run.sh prepares");
    PgConnection::establish(&url).expect("the database tests/run.sh prepares accepts connections")
}

#[test]
fn a_tenant_holds_one_admin_grant_on_its_organization() {
    connection().test_transaction::<_, diesel::result::Error, _>(|connection| {
        let tenant = Tenant::insert(connection);
        let roles: Vec<Role> = user_grants::table
            .filter(user_grants::resource_namespace_id.eq(tenant.organization().namespace_id))
            .filter(user_grants::resource_id.eq(tenant.organization().id))
            .filter(user_grants::user_id.eq(tenant.user()))
            .select(user_grants::role)
            .load(connection)?;
        assert_eq!(roles, vec![Role::Admin]);
        Ok(())
    });
}

#[test]
fn a_tenant_publishes_the_pizza_template() {
    connection().test_transaction::<_, diesel::result::Error, _>(|connection| {
        let tenant = Tenant::insert(connection);
        tenant.pizza(&["Tomato", "Mozzarella"], connection);
        Ok(())
    });
}
