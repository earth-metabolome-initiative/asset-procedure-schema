//! A runner writes and reads the rows of typed tables it knows only by
//! `table_name_id`, on the SQLite replica.

#[cfg(target_os = "linux")]
#[global_allocator]
static ALLOCATOR: tikv_jemallocator::Jemalloc = tikv_jemallocator::Jemalloc;

use aps::{
    AssetColumns, ProcedureColumns, TypedRows, aps_asset_models::AssetModelKey,
    aps_assets::AssetKey, aps_procedure_statuses::ProcedureKey,
    aps_procedure_template_steps::ProcedureTemplateStepKey,
    aps_procedure_templates::ProcedureTemplateKey, aps_slot_roles::ProcedureTemplateSlotKey,
    asset_models, containers, procedures, resources, storage_procedures,
};
use aps_test_utils::{Replica, Tenant};
use aps_traits::CanContain;
use diesel::{
    ExpressionMethods, QueryDsl, QueryResult, RunQueryDsl, SqliteConnection,
    connection::SimpleConnection,
};
use diesel_builders::{BuildableTable, Insert, prelude::*};
use procedure_like::{
    rows::{ColumnValue, TypedRowError},
    shape::SqlType,
};
use rosetta_utc::TimestampUTC;
use rosetta_uuid::Uuid;

/// `id` as a SQLite blob literal.
fn blob(id: Uuid) -> String {
    format!("x'{}'", id.to_string().replace('-', ""))
}

/// The namespace and identifier of a row as two SQLite blob literals, in the
/// order the schema declares them.
fn pair(namespace_id: Uuid, id: Uuid) -> String {
    format!("{}, {}", blob(namespace_id), blob(id))
}

/// `error` as the error a replica write rolls back on.
fn rolled_back(error: impl Into<TypedRowError>) -> diesel::result::Error {
    diesel::result::Error::QueryBuilderError(error.into().into())
}

/// A tenant's published storage template, storing a vial into a fridge at
/// 277.15 K, and a published root template running it as its one step.
struct Storage {
    /// The storage template.
    template: ProcedureTemplateKey,
    /// The fridge model.
    fridge: AssetModelKey,
    /// The vial model.
    vial: AssetModelKey,
    /// The fridge slot of the storage template.
    fridge_slot: ProcedureTemplateSlotKey,
    /// The vial slot of the storage template.
    vial_slot: ProcedureTemplateSlotKey,
    /// The root template.
    root: ProcedureTemplateKey,
    /// The step of the root template running the storage template.
    step: ProcedureTemplateStepKey,
}

/// Inserts template `id` named `name` into the typed template table `table`,
/// with a fridge slot and a vial slot placed into it, both input slots of
/// one asset, all in the tenant's namespace.
fn template(
    tenant: &Tenant,
    table: &str,
    name: &str,
    [id, fridge_slot, vial_slot]: [Uuid; 3],
    [fridge, vial]: [AssetModelKey; 2],
    conn: &mut SqliteConnection,
) -> QueryResult<()> {
    let (namespace, organization, project) =
        (tenant.namespace(), tenant.organization(), tenant.project());
    let organization = pair(organization.namespace_id, organization.id);
    let (project, user) = (pair(project.namespace_id, project.id), blob(tenant.user()));
    let (id, fridge_slot, vial_slot) =
        (pair(namespace, id), pair(namespace, fridge_slot), pair(namespace, vial_slot));
    let (fridge, vial) = (pair(fridge.namespace_id, fridge.id), pair(vial.namespace_id, vial.id));
    conn.batch_execute(&format!(
        "INSERT INTO resources
            (namespace_id, id, kind, organization_namespace_id, organization_id, parent_namespace_id, parent_id,
            parent_kind, created_by_id)
            VALUES ({id}, 'ownable', {organization}, {project}, 'project', {user});
        INSERT INTO procedure_templates
            (namespace_id, id, organization_namespace_id, organization_id, project_namespace_id, project_id,
            table_name_id, name, first_version_namespace_id, first_version_id, live_namespace_id, live_id)
            VALUES ({id}, {organization}, {project}, '{table}', '{name}', {id}, {id});
        INSERT INTO procedure_template_slots
            (namespace_id, id, organization_namespace_id, organization_id, procedure_template_namespace_id,
            procedure_template_id, name, asset_model_namespace_id, asset_model_id, asset_model_organization_namespace_id,
            asset_model_organization_id, role_id, minimum_count, maximum_count)
            VALUES ({fridge_slot}, {organization}, {id}, 'fridge', {fridge}, {organization}, 'input', 1, 1);
        INSERT INTO procedure_template_slots
            (namespace_id, id, organization_namespace_id, organization_id, procedure_template_namespace_id,
            procedure_template_id, name, asset_model_namespace_id, asset_model_id, asset_model_organization_namespace_id,
            asset_model_organization_id, role_id, minimum_count, maximum_count, placed_into_slot_namespace_id,
            placed_into_slot_id)
            VALUES ({vial_slot}, {organization}, {id}, 'vial', {vial}, {organization}, 'input', 1, 1, {fridge_slot});"
    ))
}

/// Publishes template `key`.
fn publish(key: ProcedureTemplateKey, conn: &mut SqliteConnection) -> QueryResult<()> {
    conn.batch_execute(&format!(
        "UPDATE procedure_templates SET state_id = 'published' WHERE namespace_id = {} AND id = {}",
        blob(key.namespace_id),
        blob(key.id)
    ))
}

/// A replica acting as a tenant holding a [`Storage`].
fn storage() -> (Replica, Tenant, Storage) {
    let mut replica = Replica::new();
    let tenant = replica.deliver(|conn| Ok(Tenant::insert(conn))).unwrap();
    replica.act_as(Some(tenant.user()));
    let namespace = tenant.namespace();
    let [template_id, fridge_slot, vial_slot, root, root_fridge, root_vial, step] =
        [(); 7].map(|()| Uuid::new_v4());
    let (fridge, vial) = replica
        .write(|conn| {
            let fridge = tenant.container_model("Fridge", conn);
            let vial = tenant.physical_asset_model("Vial", conn);
            fridge
                .can_contain(namespace, &vial, 1, tenant.user(), conn)
                .expect("fridge holds a vial");
            let fridge = AssetModelKey {
                namespace_id: fridge.get_column::<asset_models::namespace_id>(),
                id: fridge.get_column::<asset_models::id>(),
            };
            let vial = AssetModelKey {
                namespace_id: vial.get_column::<asset_models::namespace_id>(),
                id: vial.get_column::<asset_models::id>(),
            };
            let storage = [template_id, fridge_slot, vial_slot];
            template(&tenant, "storage_procedure_templates", "Store", storage, [fridge, vial], conn)?;
            let organization = tenant.organization();
            let organization = pair(organization.namespace_id, organization.id);
            let (template_id, fridge_slot, vial_slot) = (
                pair(namespace, template_id),
                pair(namespace, fridge_slot),
                pair(namespace, vial_slot),
            );
            let (fridge_id, vial_id) =
                (pair(fridge.namespace_id, fridge.id), pair(vial.namespace_id, vial.id));
            conn.batch_execute(&format!(
                "INSERT INTO storage_procedure_templates
                    (namespace_id, id, organization_namespace_id, organization_id, stored_into_slot_namespace_id,
                    stored_into_slot_id, stored_into_model_namespace_id, stored_into_model_id,
                    stored_into_model_organization_namespace_id, stored_into_model_organization_id,
                    stored_asset_slot_namespace_id, stored_asset_slot_id, stored_asset_model_namespace_id,
                    stored_asset_model_id, stored_asset_model_organization_namespace_id,
                    stored_asset_model_organization_id, temperature_k)
                    VALUES ({template_id}, {organization}, {fridge_slot}, {fridge_id}, {organization}, {vial_slot},
                    {vial_id}, {organization}, 277.15);"
            ))?;
            Ok((fridge, vial))
        })
        .unwrap();
    let template_key = ProcedureTemplateKey { namespace_id: namespace, id: template_id };
    let root_key = ProcedureTemplateKey { namespace_id: namespace, id: root };
    replica.write(|conn| publish(template_key, conn)).unwrap();
    replica
        .write(|conn| {
            let slots = [root, root_fridge, root_vial];
            template(&tenant, "procedure_templates", "Store samples", slots, [fridge, vial], conn)?;
            let organization = tenant.organization();
            let organization = pair(organization.namespace_id, organization.id);
            let (root, step, child) =
                (pair(namespace, root), pair(namespace, step), pair(namespace, template_id));
            let mut statements = format!(
                "INSERT INTO procedure_template_steps
                    (namespace_id, id, organization_namespace_id, organization_id, parent_template_namespace_id,
                    parent_template_id, name, position)
                    VALUES ({step}, {organization}, {root}, 'store', 0);
                INSERT INTO procedure_template_step_alternatives
                    (step_namespace_id, step_id, parent_template_namespace_id, parent_template_id,
                    child_template_namespace_id, child_template_id, child_template_organization_namespace_id,
                    child_template_organization_id, organization_namespace_id, organization_id, position)
                    VALUES ({step}, {root}, {child}, {organization}, {organization}, 0);"
            );
            for (child_slot, parent_slot, model) in
                [(fridge_slot, root_fridge, fridge), (vial_slot, root_vial, vial)]
            {
                let (child_slot, parent_slot, model) = (
                    pair(namespace, child_slot),
                    pair(namespace, parent_slot),
                    pair(model.namespace_id, model.id),
                );
                statements.push_str(&format!(
                    "INSERT INTO procedure_template_slot_bindings
                        (step_namespace_id, step_id, child_slot_namespace_id, child_slot_id,
                        parent_template_namespace_id, parent_template_id, child_template_namespace_id,
                        child_template_id, child_template_organization_namespace_id, child_template_organization_id,
                        parent_slot_namespace_id, parent_slot_id, child_asset_model_namespace_id, child_asset_model_id,
                        parent_asset_model_namespace_id, parent_asset_model_id,
                        parent_asset_model_organization_namespace_id, parent_asset_model_organization_id,
                        child_role_id, parent_role_id, child_minimum_count, child_maximum_count, organization_namespace_id,
                        organization_id)
                        VALUES ({step}, {child_slot}, {root}, {child}, {organization}, {parent_slot}, {model},
                        {model}, {organization}, 'input', 'input', 1, 1, {organization});"
                ));
            }
            conn.batch_execute(&statements)
        })
        .unwrap();
    replica.write(|conn| publish(root_key, conn)).unwrap();
    let storage = Storage {
        template: template_key,
        fridge,
        vial,
        fridge_slot: ProcedureTemplateSlotKey {
            procedure_template_namespace_id: namespace,
            procedure_template_id: template_id,
            namespace_id: namespace,
            id: fridge_slot,
        },
        vial_slot: ProcedureTemplateSlotKey {
            procedure_template_namespace_id: namespace,
            procedure_template_id: template_id,
            namespace_id: namespace,
            id: vial_slot,
        },
        root: root_key,
        step: ProcedureTemplateStepKey {
            parent_template_namespace_id: namespace,
            parent_template_id: root,
            namespace_id: namespace,
            id: step,
        },
    };
    (replica, tenant, storage)
}

/// The columns of a run of `template` by `tenant` as the root of its tree,
/// in progress since `at`.
fn in_progress(
    tenant: &Tenant,
    template: ProcedureTemplateKey,
    at: TimestampUTC,
) -> ProcedureColumns {
    let key = ProcedureKey { namespace_id: tenant.namespace(), id: Uuid::new_v4() };
    ProcedureColumns {
        key,
        organization: tenant.organization(),
        project: tenant.project(),
        created_by_id: tenant.user(),
        procedure_template: template,
        procedure_template_organization: tenant.organization(),
        status_id: "in_progress".to_owned(),
        parent_procedure: None,
        parent_template: None,
        step: None,
        root_procedure: key,
        iteration: 1,
        planned_for: None,
        started_at: Some(at),
        ended_at: None,
        performed_by_id: Some(tenant.user()),
        note: None,
    }
}

/// The columns of a planned run of the storage step of `root`, a run of the
/// root template.
fn planned_step(tenant: &Tenant, storage: &Storage, root: &ProcedureColumns) -> ProcedureColumns {
    ProcedureColumns {
        key: ProcedureKey { namespace_id: tenant.namespace(), id: Uuid::new_v4() },
        procedure_template: storage.template,
        status_id: "planned".to_owned(),
        parent_procedure: Some(root.key),
        parent_template: Some(storage.root),
        step: Some(storage.step),
        root_procedure: root.key,
        started_at: None,
        performed_by_id: None,
        ..in_progress(tenant, storage.template, TimestampUTC::now())
    }
}

/// Inserts the untyped run `columns` of the root template.
fn insert_root(columns: &ProcedureColumns, conn: &mut SqliteConnection) -> QueryResult<()> {
    let (key, organization, project) = (columns.key, columns.organization, columns.project);
    let template = columns.procedure_template;
    let builder = procedures::table::try_builder()
        .map_err(rolled_back)?
        .set_column::<resources::namespace_id>(key.namespace_id)
        .set_column::<resources::id>(key.id)
        .set_column::<resources::organization_namespace_id>(organization.namespace_id)
        .set_column::<resources::organization_id>(organization.id)
        .set_column::<resources::parent_namespace_id>(Some(project.namespace_id))
        .set_column::<resources::parent_id>(Some(project.id))
        .set_column::<resources::created_by_id>(Some(columns.created_by_id))
        .set_column::<procedures::organization_namespace_id>(organization.namespace_id)
        .set_column::<procedures::organization_id>(organization.id)
        .set_column::<procedures::project_namespace_id>(project.namespace_id)
        .set_column::<procedures::project_id>(project.id)
        .set_column::<procedures::table_name_id>(aps::TableKind::Procedures)
        .set_column::<procedures::procedure_template_namespace_id>(template.namespace_id)
        .set_column::<procedures::procedure_template_id>(template.id)
        .set_column::<procedures::status_id>(columns.status_id.clone())
        .set_column::<procedures::parent_procedure_namespace_id>(None)
        .set_column::<procedures::parent_procedure_id>(None)
        .set_column::<procedures::parent_template_namespace_id>(None)
        .set_column::<procedures::parent_template_id>(None)
        .set_column::<procedures::step_namespace_id>(None)
        .set_column::<procedures::step_id>(None)
        .set_column::<procedures::root_procedure_namespace_id>(key.namespace_id)
        .set_column::<procedures::root_procedure_id>(key.id)
        .set_column::<procedures::planned_for>(None)
        .set_column::<procedures::performed_by_id>(columns.performed_by_id)
        .try_set_column::<procedures::started_at>(columns.started_at)
        .map_err(rolled_back)?
        .try_set_column::<procedures::ended_at>(None)
        .map_err(rolled_back)?
        .try_set_column::<procedures::note>(None)
        .map_err(rolled_back)?;
    builder.insert(conn).map_err(rolled_back)?;
    Ok(())
}

/// Binds the slots of the storage run `run` to the fridge and vial models,
/// with the assets left open.
fn bind_models(
    storage: &Storage,
    run: &ProcedureColumns,
    conn: &mut SqliteConnection,
) -> QueryResult<()> {
    let organization = pair(run.organization.namespace_id, run.organization.id);
    let procedure = pair(run.key.namespace_id, run.key.id);
    let template = pair(storage.template.namespace_id, storage.template.id);
    for (slot, model) in [(storage.fridge_slot, storage.fridge), (storage.vial_slot, storage.vial)]
    {
        let id = pair(run.key.namespace_id, Uuid::new_v4());
        let (slot, model) = (pair(slot.namespace_id, slot.id), pair(model.namespace_id, model.id));
        conn.batch_execute(&format!(
            "INSERT INTO procedure_assets
                (namespace_id, id, organization_namespace_id, organization_id, procedure_namespace_id, procedure_id,
                procedure_template_namespace_id, procedure_template_id, slot_namespace_id, slot_id,
                slot_asset_model_namespace_id, slot_asset_model_id, slot_role_id, asset_model_namespace_id,
                asset_model_id, asset_model_organization_namespace_id, asset_model_organization_id)
                VALUES ({id}, {organization}, {procedure}, {template}, {slot}, {model}, 'input', {model},
                {organization});"
        ))?;
    }
    Ok(())
}

/// Moves procedure `key` to `status`, ending it at `at`.
fn end(
    key: ProcedureKey,
    status: &str,
    at: TimestampUTC,
    conn: &mut SqliteConnection,
) -> QueryResult<usize> {
    diesel::update(procedures::table.find(key))
        .set((procedures::status_id.eq(status), procedures::ended_at.eq(Some(at))))
        .execute(conn)
}

/// The status the typed copy of storage run `key` holds.
fn typed_status(key: ProcedureKey, conn: &mut SqliteConnection) -> String {
    storage_procedures::table
        .filter(storage_procedures::namespace_id.eq(key.namespace_id))
        .filter(storage_procedures::id.eq(key.id))
        .select(storage_procedures::status_id)
        .first(conn)
        .unwrap()
}

#[test]
fn a_typed_run_takes_corrects_and_keeps_its_measurement_through_completion() {
    let (mut replica, tenant, storage) = storage();
    let at = TimestampUTC::now();
    let run = in_progress(&tenant, storage.template, at);
    let key = run.key;
    replica
        .write(|conn| {
            conn.insert_typed_procedure("storage_procedures", &run).map_err(rolled_back)?;
            bind_models(&storage, &run, conn)
        })
        .unwrap();
    let conn = replica.connection();
    assert_eq!(
        conn.typed_values("storage_procedures", key.into()).unwrap(),
        vec![("temperature_k", None)]
    );
    let measured = Some(ColumnValue::DoublePrecision(278.0));
    replica
        .write(|conn| {
            conn.set_measurements("storage_procedures", key, &[("temperature_k", measured.clone())])
                .map_err(rolled_back)
        })
        .unwrap();
    let conn = replica.connection();
    assert_eq!(
        conn.typed_values("storage_procedures", key.into()).unwrap(),
        vec![("temperature_k", measured.clone())]
    );
    replica
        .write(|conn| {
            conn.set_measurements("storage_procedures", key, &[("temperature_k", None)])
                .map_err(rolled_back)
        })
        .unwrap();
    let conn = replica.connection();
    assert_eq!(
        conn.typed_values("storage_procedures", key.into()).unwrap(),
        vec![("temperature_k", None)]
    );
    assert!(replica.write(|conn| end(key, "completed", at, conn)).is_err());
    replica
        .write(|conn| {
            conn.set_measurements(
                "storage_procedures",
                key,
                &[("temperature_k", measured.clone())],
            )
            .map_err(rolled_back)?;
            end(key, "completed", at, conn)
        })
        .unwrap();
    let conn = replica.connection();
    assert_eq!(typed_status(key, conn), "completed");
    assert_eq!(
        conn.typed_values("storage_procedures", key.into()).unwrap(),
        vec![("temperature_k", measured)]
    );
}

/// A replica holding a [`Storage`], a run of its root template in progress
/// and a planned run of the storage step under it, with the planned run's
/// columns.
fn planned() -> (Replica, ProcedureColumns) {
    let (mut replica, tenant, storage) = storage();
    let root = in_progress(&tenant, storage.root, TimestampUTC::now());
    let step = planned_step(&tenant, &storage, &root);
    replica
        .write(|conn| {
            insert_root(&root, conn)?;
            conn.insert_typed_procedure("storage_procedures", &step).map_err(rolled_back)
        })
        .unwrap();
    (replica, step)
}

#[test]
fn a_planned_step_run_holds_no_measurement_until_skipped() {
    let (mut replica, step) = planned();
    let conn = replica.connection();
    assert_eq!(typed_status(step.key, conn), "planned");
    assert_eq!(
        conn.typed_values("storage_procedures", step.key.into()).unwrap(),
        vec![("temperature_k", None)]
    );
    replica
        .write(|conn| {
            diesel::update(procedures::table.find(step.key))
                .set((
                    procedures::status_id.eq("skipped"),
                    procedures::ended_at.eq(Some(TimestampUTC::now())),
                    procedures::note.eq(Some("the fridge is broken")),
                ))
                .execute(conn)
        })
        .unwrap();
    let conn = replica.connection();
    assert_eq!(typed_status(step.key, conn), "skipped");
    assert_eq!(
        conn.typed_values("storage_procedures", step.key.into()).unwrap(),
        vec![("temperature_k", None)]
    );
}

#[test]
fn an_aborted_step_run_keeps_no_measurement() {
    let (mut replica, step) = planned();
    replica.write(|conn| end(step.key, "aborted", TimestampUTC::now(), conn)).unwrap();
    let conn = replica.connection();
    assert_eq!(typed_status(step.key, conn), "aborted");
    assert_eq!(
        conn.typed_values("storage_procedures", step.key.into()).unwrap(),
        vec![("temperature_k", None)]
    );
}

#[test]
fn a_typed_template_shows_its_setpoints() {
    let (mut replica, _, storage) = storage();
    let conn = replica.connection();
    assert_eq!(
        conn.typed_values("storage_procedure_templates", storage.template.into()).unwrap(),
        vec![
            ("temperature_k", Some(ColumnValue::DoublePrecision(277.15))),
            ("temperature_tolerance_percentage", Some(ColumnValue::DoublePrecision(1.0))),
        ]
    );
}

#[test]
fn a_measurement_refuses_an_unknown_table_an_unknown_column_and_a_wrong_type() {
    let (mut replica, tenant, _) = storage();
    let conn = replica.connection();
    let key = ProcedureKey { namespace_id: tenant.namespace(), id: Uuid::new_v4() };
    let celsius = Some(ColumnValue::DoublePrecision(4.0));
    assert!(matches!(
        conn.set_measurements("procedures", key, &[("temperature_k", celsius.clone())]),
        Err(TypedRowError::UnknownTable(table)) if table == "procedures"
    ));
    assert!(matches!(
        conn.set_measurements("storage_procedures", key, &[("temperature_c", celsius)]),
        Err(TypedRowError::UnknownColumn { table: "storage_procedures", column }) if column == "temperature_c"
    ));
    assert!(matches!(
        conn.set_measurements(
            "storage_procedures",
            key,
            &[("temperature_k", Some(ColumnValue::SmallInt(4)))]
        ),
        Err(TypedRowError::ColumnType {
            table: "storage_procedures",
            column: "temperature_k",
            expected: SqlType::DoublePrecision,
            given: SqlType::SmallInt,
        })
    ));
}

/// The columns of an asset named `name` of `model` created by `tenant`.
fn asset(tenant: &Tenant, model: AssetModelKey, name: &str) -> AssetColumns {
    AssetColumns {
        key: AssetKey { namespace_id: tenant.namespace(), id: Uuid::new_v4() },
        organization: tenant.organization(),
        project: tenant.project(),
        created_by_id: tenant.user(),
        model,
        model_organization: tenant.organization(),
        name: name.to_owned(),
        description: None,
    }
}

#[test]
fn a_produced_container_is_inserted_as_a_row_of_its_model() {
    let (mut replica, tenant, storage) = storage();
    let fridge = asset(&tenant, storage.fridge, "Fridge 1");
    replica
        .write(|conn| conn.insert_produced_asset("containers", &fridge, &[]).map_err(rolled_back))
        .unwrap();
    let model: (Uuid, Uuid) = containers::table
        .filter(containers::namespace_id.eq(fridge.key.namespace_id))
        .filter(containers::id.eq(fridge.key.id))
        .select((containers::container_model_namespace_id, containers::container_model_id))
        .first(replica.connection())
        .unwrap();
    assert_eq!(model, (storage.fridge.namespace_id, storage.fridge.id));
}

#[test]
fn a_produced_asset_refuses_a_missing_or_unknown_value() {
    let (mut replica, tenant, storage) = storage();
    let conn = replica.connection();
    let fridge = asset(&tenant, storage.fridge, "Fridge 1");
    assert!(matches!(
        conn.insert_produced_asset("containers", &fridge, &[("volume_l", ColumnValue::DoublePrecision(1.0))]),
        Err(TypedRowError::UnknownColumn { table: "containers", column }) if column == "volume_l"
    ));
    assert!(matches!(
        conn.insert_produced_asset("samples", &fridge, &[]),
        Err(TypedRowError::MissingValue {
            table: "samples",
            column: "sample_source_model_namespace_id"
        })
    ));
}
