//! The keys the live queries follow rows by, on the rows a run records on the
//! SQLite replica.

#[cfg(target_os = "linux")]
#[global_allocator]
static ALLOCATOR: tikv_jemallocator::Jemalloc = tikv_jemallocator::Jemalloc;

use aps_connetto::RunParameterValues;
use aps_procedure_statuses::{Procedure, procedures};
use aps_procedure_template_parameters::{
    ProcedureParameterValue, ProcedureTemplateParameter, procedure_parameter_values,
    procedure_template_parameters,
};
use aps_procedure_templates::procedure_templates;
use aps_test_utils::{Replica, Tenant};
use aps_traits::{ProcedureTemplateNode, SlotRole, validation::validated};
use connetto_client::KeyedSpec;
use diesel::{
    ExpressionMethods, QueryDsl, RunQueryDsl, SelectableHelper, connection::SimpleConnection,
};
use diesel_builders::{GetColumnExt, TrySetColumnExt};
use procedure_template_visitor::{GuidedProcedure, GuidedProcedureError, ProcedureTemplateGraph};
use rosetta_utc::TimestampUTC;
use rosetta_uuid::Uuid;

/// `id` as a SQLite blob literal.
fn blob(id: Uuid) -> String {
    format!("x'{}'", id.to_string().replace('-', ""))
}

#[test]
fn a_parameter_value_is_keyed_by_its_procedure_and_its_parameter() {
    let mut replica = Replica::new();
    let tenant = replica.deliver(|conn| Ok(Tenant::insert(conn))).unwrap();
    replica.act_as(Some(tenant.user()));
    let (namespace, organization) = (tenant.namespace(), tenant.organization());
    let parameter = Uuid::new_v4();
    let at = TimestampUTC::now();
    let template = replica
        .write(|conn| {
            let pizza = tenant.physical_asset_model("Pizza", conn);
            let bake = tenant.procedure_template("Bake", conn);
            bake.slot(namespace, "pizza", &pizza, SlotRole::Input, 1, Some(1), conn).unwrap();
            let template = (
                bake.get_column::<procedure_templates::namespace_id>(),
                bake.get_column::<procedure_templates::id>(),
            );
            conn.batch_execute(&format!(
                "INSERT INTO procedure_template_parameters
                    (namespace_id, id, organization_namespace_id, organization_id, procedure_template_namespace_id,
                    procedure_template_id, name, value_kind_id, quantity_kind_id, default_number, minimum_number,
                    maximum_number)
                    VALUES ({}, {}, {}, {}, {}, {}, 'temperature', 'number', 'temperature', 480.0, 300.0, 600.0);",
                blob(namespace),
                blob(parameter),
                blob(organization.namespace_id),
                blob(organization.id),
                blob(template.0),
                blob(template.1),
            ))?;
            bake.publish(conn)?;
            let graph = ProcedureTemplateGraph::new(&bake, conn)?;
            GuidedProcedure::new(
                &graph,
                namespace,
                organization,
                tenant.project(),
                tenant.user(),
                conn,
            )
            .and_then::<procedures::table, GuidedProcedureError>(|builder, slots, _| {
                slots.bind_model("pizza", &pizza)?;
                let builder =
                    validated(builder.try_set_column::<procedures::started_at>(Some(at)))?;
                Ok(validated(builder.try_set_column::<procedures::ended_at>(Some(at)))?)
            })
            .and_then(GuidedProcedure::finish)
            .expect("run recorded");
            Ok(template)
        })
        .unwrap();
    let procedure = procedures::table
        .filter(procedures::procedure_template_namespace_id.eq(template.0))
        .filter(procedures::procedure_template_id.eq(template.1))
        .select(Procedure::as_select())
        .first(replica.connection())
        .unwrap();
    let recorded = procedure.key();
    replica
        .deliver(|conn| {
            conn.batch_execute(&format!(
                "INSERT INTO procedure_parameter_values
                    (procedure_namespace_id, procedure_id, parameter_namespace_id, parameter_id,
                    procedure_template_namespace_id, procedure_template_id, value_kind_id,
                    organization_namespace_id, organization_id, number_value)
                    VALUES ({}, {}, {}, {}, {}, {}, 'number', {}, {}, 480.0);",
                blob(recorded.namespace_id),
                blob(recorded.id),
                blob(namespace),
                blob(parameter),
                blob(template.0),
                blob(template.1),
                blob(organization.namespace_id),
                blob(organization.id),
            ))
        })
        .unwrap();

    let conn = replica.connection();
    let declared = procedure_template_parameters::table
        .filter(procedure_template_parameters::id.eq(parameter))
        .select(ProcedureTemplateParameter::as_select())
        .first(conn)
        .unwrap();
    let value = procedure_parameter_values::table
        .select(ProcedureParameterValue::as_select())
        .first(conn)
        .unwrap();
    assert_eq!(RunParameterValues::key(&value), (recorded, declared.key()));
}
