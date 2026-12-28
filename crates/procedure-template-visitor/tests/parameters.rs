//! The step alternatives, the parameters a template declares and the values its
//! parent's steps fix for them, as the template graph loads them.

#[cfg(target_os = "linux")]
#[global_allocator]
static ALLOCATOR: tikv_jemallocator::Jemalloc = tikv_jemallocator::Jemalloc;

use aps_app_installations::{
    procedure_template_parameters, procedure_template_step_alternatives,
    procedure_template_step_parameters,
};
use aps_procedure_templates::{procedure_template_steps, procedure_templates};
use aps_test_utils::{Replica, Tenant};
use aps_traits::{ProcedureTemplateNode, ProcedureTemplateStepNode, SlotRole};
use diesel::{QueryResult, SqliteConnection, connection::SimpleConnection};
use diesel_builders::GetColumnExt;
use procedure_template_visitor::ProcedureTemplateGraph;
use rosetta_uuid::Uuid;

/// `id` as a SQLite blob literal.
fn blob(id: Uuid) -> String {
    format!("x'{}'", id.to_string().replace('-', ""))
}

/// Inserts into template `template` of `tenant` the parameter `id`, in the
/// tenant's namespace, named `name`, with its kind columns given as SQL
/// literals.
fn parameter(
    tenant: &Tenant,
    template: (Uuid, Uuid),
    id: Uuid,
    name: &str,
    kind: &str,
    conn: &mut SqliteConnection,
) -> QueryResult<()> {
    let organization = tenant.organization();
    let (namespace, organization_namespace, organization) =
        (blob(tenant.namespace()), blob(organization.namespace_id), blob(organization.id));
    let (template_namespace, template, id) = (blob(template.0), blob(template.1), blob(id));
    conn.batch_execute(&format!(
        "INSERT INTO procedure_template_parameters
            (namespace_id, id, organization_namespace_id, organization_id, procedure_template_namespace_id,
            procedure_template_id, name, value_kind_id, quantity_kind_id, default_number, minimum_number,
            maximum_number)
            VALUES ({namespace}, {id}, {organization_namespace}, {organization}, {template_namespace}, {template},
            '{name}', {kind});"
    ))
}

#[test]
fn the_graph_loads_template_parameters_and_the_values_steps_fix() {
    let mut replica = Replica::new();
    let tenant = replica.deliver(|conn| Ok(Tenant::insert(conn))).unwrap();
    replica.act_as(Some(tenant.user()));
    let (temperature, minutes) = (Uuid::new_v4(), Uuid::new_v4());
    let graph = replica
        .write(|conn| {
            let pizza = tenant.asset_model("Pizza", None, conn);
            let bake = tenant.procedure_template("Bake", conn);
            let namespace = tenant.namespace();
            let baked =
                bake.slot(namespace, "pizza", &pizza, SlotRole::Input, 1, Some(1), conn).unwrap();
            let bake_key = (
                bake.get_column::<procedure_templates::namespace_id>(),
                bake.get_column::<procedure_templates::id>(),
            );
            parameter(
                &tenant,
                bake_key,
                temperature,
                "temperature",
                "'number', 'temperature', 480.0, 300.0, 600.0",
                conn,
            )?;
            parameter(&tenant, bake_key, minutes, "minutes", "'number', 'duration', NULL, 0.0, NULL", conn)?;
            bake.publish(conn)?;
            let make = tenant.procedure_template("Make a pizza", conn);
            let made =
                make.slot(namespace, "pizza", &pizza, SlotRole::Input, 1, Some(1), conn).unwrap();
            let step = make.step(namespace, &bake, "bake", 0, conn).unwrap();
            step.bind(&baked, &made, conn).unwrap();
            let organization = tenant.organization();
            conn.batch_execute(&format!(
                "INSERT INTO procedure_template_step_parameters
                    (step_namespace_id, step_id, parameter_namespace_id, parameter_id, parent_template_namespace_id,
                    parent_template_id, child_template_namespace_id, child_template_id,
                    child_template_organization_namespace_id, child_template_organization_id, value_kind_id,
                    organization_namespace_id, organization_id, number_value)
                    VALUES ({}, {}, {}, {}, {}, {}, {}, {}, {}, {}, 'number', {}, {}, 500.0);",
                blob(step.get_column::<procedure_template_steps::namespace_id>()),
                blob(step.get_column::<procedure_template_steps::id>()),
                blob(namespace),
                blob(temperature),
                blob(make.get_column::<procedure_templates::namespace_id>()),
                blob(make.get_column::<procedure_templates::id>()),
                blob(bake_key.0),
                blob(bake_key.1),
                blob(organization.namespace_id),
                blob(organization.id),
                blob(organization.namespace_id),
                blob(organization.id),
            ))?;
            ProcedureTemplateGraph::new(&make, conn)
        })
        .unwrap();

    let step = &graph.root().task_graph().steps()[0];
    let bake = graph.child_of(step);
    let parameters: Vec<_> = bake
        .parameters()
        .iter()
        .map(|parameter| {
            (
                parameter.get_column::<procedure_template_parameters::id>(),
                parameter.get_column::<procedure_template_parameters::default_number>(),
            )
        })
        .collect();
    assert_eq!(parameters, vec![(minutes, None), (temperature, Some(480.0))]);
    assert!(graph.root().parameters().is_empty());
    let fixed: Vec<_> = step
        .parameters()
        .iter()
        .map(|fixed| {
            (
                fixed.get_column::<procedure_template_step_parameters::parameter_id>(),
                fixed.get_column::<procedure_template_step_parameters::number_value>(),
            )
        })
        .collect();
    assert_eq!(fixed, vec![(temperature, Some(500.0))]);
}

#[test]
fn a_step_runs_the_alternative_at_the_lowest_position() {
    let mut replica = Replica::new();
    let tenant = replica.deliver(|conn| Ok(Tenant::insert(conn))).unwrap();
    replica.act_as(Some(tenant.user()));
    let (graph, expected) = replica
        .write(|conn| {
            let pizza = tenant.physical_asset_model("Pizza", conn);
            let namespace = tenant.namespace();
            let organization = tenant.organization();
            let [oven, pan, grill] = ["Oven", "Pan", "Grill"].map(|name| {
                let template = tenant.procedure_template(name, conn);
                template.slot(namespace, "pizza", &pizza, SlotRole::Input, 1, Some(1), conn).unwrap();
                template.publish(conn).unwrap();
                template
            });
            let make = tenant.procedure_template("Make a pizza", conn);
            let step = make.step(namespace, &oven, "bake", 0, conn).unwrap();
            for (alternative, position) in [(&grill, 2), (&pan, 1)] {
                conn.batch_execute(&format!(
                    "INSERT INTO procedure_template_step_alternatives
                        (step_namespace_id, step_id, parent_template_namespace_id, parent_template_id,
                        child_template_namespace_id, child_template_id, organization_namespace_id,
                        organization_id, child_template_organization_namespace_id,
                        child_template_organization_id, position)
                        VALUES ({}, {}, {}, {}, {}, {}, {organization_namespace}, {organization},
                        {organization_namespace}, {organization}, {position});",
                    blob(step.get_column::<procedure_template_steps::namespace_id>()),
                    blob(step.get_column::<procedure_template_steps::id>()),
                    blob(make.get_column::<procedure_templates::namespace_id>()),
                    blob(make.get_column::<procedure_templates::id>()),
                    blob(alternative.get_column::<procedure_templates::namespace_id>()),
                    blob(alternative.get_column::<procedure_templates::id>()),
                    organization_namespace = blob(organization.namespace_id),
                    organization = blob(organization.id),
                ))?;
            }
            let expected =
                [&oven, &pan, &grill].map(|template| template.get_column::<procedure_templates::id>());
            Ok((ProcedureTemplateGraph::new(&make, conn)?, expected))
        })
        .unwrap();

    let step = &graph.root().task_graph().steps()[0];
    let children: Vec<_> = step
        .alternatives()
        .iter()
        .map(|alternative| {
            alternative.get_column::<procedure_template_step_alternatives::child_template_id>()
        })
        .collect();
    assert_eq!(children, expected);
    assert_eq!(step.child_template().id, expected[0]);
}
