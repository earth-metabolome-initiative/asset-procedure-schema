//! Validates the migration sequence applied by `tests/run.sh`.

use std::path::Path;

use aps_test_image::{SCOPE_POLICIES, connetto_schema_lint::SCHEMAS};
use pg_diesel::PgDieselDatabase;
use sql_procedure_rules::register_procedure_constraints;
use sqlippy::prelude::*;

#[test]
fn validate_schema() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let lease = aps_test_image::pool().unwrap().lease().unwrap();
    let base = aps_test_image::apply_base(&root, &lease).unwrap();
    base.aps
        .apply(
            &aps_test_image::read(&root.join("sql").join(SCOPE_POLICIES).join("up.sql")).unwrap(),
        )
        .unwrap();
    let database = base.aps.read(SCHEMAS).unwrap();
    drop(base);
    lease.close().unwrap();
    let mut constrainer = GenericConstrainer::<PgDieselDatabase>::default();
    register_procedure_constraints(&mut constrainer);
    constrainer.validate_schema(&database).unwrap();
}
