//! The replica keeps the server's tables to the server's deliveries.

#[cfg(target_os = "linux")]
#[global_allocator]
static ALLOCATOR: tikv_jemallocator::Jemalloc = tikv_jemallocator::Jemalloc;

use std::collections::HashSet;

use aps::{
    TableKind, agent_consents, asset_model_ancestors, asset_model_drawings, asset_models,
    asset_property_values, assets, catalog_function_parameters, catalog_functions, drawings,
    installation_optional_tables, model_property_declarations, model_property_values,
    origin_presences, procedure_template_argument_values, procedure_template_call_bindings,
    procedure_template_derived_arguments, procedure_template_derived_variables,
    procedure_template_origin_condition_arguments, procedure_template_origin_conditions,
    procedure_template_origin_requirements, procedure_template_parameters,
    procedure_template_property_variables, procedure_template_rule_number_pairs,
    procedure_template_rule_reads, procedure_template_rules, procedure_template_statements,
    procedure_template_step_alternatives, procedure_template_step_edges,
    procedure_template_step_time_limits, procedure_template_steps, procedure_template_variables,
    procedure_templates, procedure_values, resources, unit_rules, value_declarations, value_kinds,
    values,
};
use aps_authz_grantee_kind::GranteeKind;
use aps_authz_resource_kind::ResourceKind;
use aps_authz_role::Role;
use aps_public_value_storage::ValueStorage;
use aps_test_utils::{CallerKind, Replica, ReplicaSettings, Tenant, translation_warnings};
use connetto_core::{
    auth::DEFAULT_USER_SETTING,
    schema::{
        ACTING_APP_SETTINGS, APP_NAMESPACE_SETTING, APP_SETTING, BOT_LIST_FUNCTION,
        BOT_LIST_SETTING, CALLER_FUNCTION, INSTALLATION_NAMESPACE_SETTING, INSTALLATION_SETTING,
        LINK_IDS_FUNCTION, LINK_IDS_SETTING, VERIFIED_EMAIL_FUNCTION, VERIFIED_EMAIL_SETTING,
    },
};
use diesel::{
    BoolExpressionMethods, ExpressionMethods, JoinOnDsl, NullableExpressionMethods, QueryDsl,
    QueryResult, RunQueryDsl, SqliteConnection, allow_tables_to_appear_in_same_query,
    dsl::sql,
    insert_into,
    result::{DatabaseErrorKind, Error},
    sql_query,
    sql_types::{Binary, Text},
    update,
};
use rosetta_utc::TimestampUTC;
use rosetta_uuid::{Uuid, diesel_impls::Uuid as UuidSql};
use sqlitegis::{
    diesel::GeographyValue,
    geo::{Geometry, Point},
};

/// Inserts the row of a new user owning a fresh namespace.
fn insert_user(connection: &mut diesel::SqliteConnection, id: Uuid) -> diesel::QueryResult<()> {
    sql_query("INSERT INTO users (id, owned_namespace_id) VALUES (?, ?)")
        .bind::<UuidSql, _>(id)
        .bind::<UuidSql, _>(Uuid::new_v4())
        .execute(connection)?;
    Ok(())
}

#[test]
fn the_template_guards_stay_on_the_replica_for_every_caller_kind() {
    for trigger in [
        "procedure_templates_publication",
        "procedure_template_variables_freeze",
        "declaration_choices_freeze",
        "procedure_template_rules_freeze",
        "procedure_template_rule_reads_freeze",
        "procedure_template_rule_number_pairs_freeze",
        "procedure_template_call_bindings_freeze",
        "procedure_template_property_variables_freeze",
        "procedure_template_derived_variables_freeze",
        "procedure_template_derived_arguments_freeze",
        "procedure_template_constraints_freeze",
        "procedure_template_constraint_arguments_freeze",
        "procedure_template_statements_freeze",
        "procedure_template_origin_requirements_freeze",
        "procedure_template_origin_conditions_freeze",
        "procedure_template_origin_condition_arguments_freeze",
        "procedure_template_argument_values_freeze",
        "procedure_template_origin_condition_values_freeze",
        "procedure_template_constraint_argument_values_freeze",
        "procedure_template_call_bindings_guard",
        "procedure_template_call_bindings_empty_output_guard",
        "procedure_template_property_variables_guard",
        "procedure_template_origin_requirements_guard",
        "procedure_template_origin_conditions_guard",
        "procedure_template_origin_condition_arguments_guard",
    ] {
        let prefix = format!("left TRIGGER {trigger} ");
        for kind in [CallerKind::Authenticated, CallerKind::BotInstallation, CallerKind::Delegated]
        {
            let role = format!("'{}'", kind.role());
            assert!(
                !translation_warnings()
                    .iter()
                    .any(|warning| warning.starts_with(&prefix) && warning.contains(&role)),
                "{trigger} is left to the server for {role}"
            );
        }
    }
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

#[test]
fn every_setting_answers_its_own_value() {
    let [user, installation_namespace, installation, app_namespace, app] =
        std::array::from_fn(|_| Uuid::new_v4());
    let mut replica = Replica::new();
    replica.set_settings(ReplicaSettings {
        user_id: Some(user),
        installation: Some((installation_namespace, installation)),
        app: Some((app_namespace, app)),
        bot_list: Some("assets:read".to_owned()),
        link_ids: Some("[]".to_owned()),
        verified_email: Some("user@example.org".to_owned()),
    });
    let functions = [
        (DEFAULT_USER_SETTING, CALLER_FUNCTION),
        (BOT_LIST_SETTING, BOT_LIST_FUNCTION),
        (LINK_IDS_SETTING, LINK_IDS_FUNCTION),
        (VERIFIED_EMAIL_SETTING, VERIFIED_EMAIL_FUNCTION),
    ]
    .into_iter()
    .chain(ACTING_APP_SETTINGS);
    for (setting, function) in functions {
        let expected = match setting {
            DEFAULT_USER_SETTING => user.as_bytes().to_vec(),
            INSTALLATION_NAMESPACE_SETTING => installation_namespace.as_bytes().to_vec(),
            INSTALLATION_SETTING => installation.as_bytes().to_vec(),
            APP_NAMESPACE_SETTING => app_namespace.as_bytes().to_vec(),
            APP_SETTING => app.as_bytes().to_vec(),
            BOT_LIST_SETTING => b"assets:read".to_vec(),
            LINK_IDS_SETTING => b"[]".to_vec(),
            VERIFIED_EMAIL_SETTING => b"user@example.org".to_vec(),
            other => panic!("no value for {other}"),
        };
        let answered = diesel::select(sql::<Binary>(&format!("CAST({function}() AS BLOB)")))
            .get_result::<Vec<u8>>(replica.connection())
            .expect(setting);
        assert_eq!(answered, expected, "{setting}");
    }
}

fn assert_message(error: Error, expected: &str) {
    let Error::DatabaseError(_, information) = error else {
        panic!("{error}");
    };
    assert!(information.message().contains(expected), "{}", information.message());
}

fn insert_resource(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    identifier: Uuid,
) -> QueryResult<()> {
    let organization = tenant.organization();
    let project = tenant.project();
    insert_into(resources::table)
        .values((
            resources::namespace_id.eq(tenant.namespace()),
            resources::id.eq(identifier),
            resources::organization_namespace_id.eq(organization.namespace_id),
            resources::organization_id.eq(organization.id),
            resources::parent_namespace_id.eq(project.namespace_id),
            resources::parent_id.eq(project.id),
            resources::parent_kind.eq(ResourceKind::Project),
            resources::kind.eq(ResourceKind::Ownable),
            resources::created_by_id.eq(tenant.user()),
        ))
        .execute(connection)?;
    Ok(())
}

fn lookup_replica() -> (Replica, Tenant, Uuid) {
    lookup_replica_for(CallerKind::Authenticated)
}

/// A replica acting as `kind`, holding a tenant with one asset model.
fn lookup_replica_for(kind: CallerKind) -> (Replica, Tenant, Uuid) {
    let mut replica = Replica::for_kind(kind);
    let tenant = replica.deliver(|connection| Ok(Tenant::insert(connection))).expect("tenant");
    replica.act_as(Some(tenant.user()));
    let model = Uuid::new_v4();
    replica
        .deliver(|connection| {
            insert_resource(connection, &tenant, model)?;
            let organization = tenant.organization();
            let project = tenant.project();
            insert_into(asset_models::table)
                .values((
                    asset_models::namespace_id.eq(tenant.namespace()),
                    asset_models::id.eq(model),
                    asset_models::organization_namespace_id.eq(organization.namespace_id),
                    asset_models::organization_id.eq(organization.id),
                    asset_models::project_namespace_id.eq(project.namespace_id),
                    asset_models::project_id.eq(project.id),
                    asset_models::table_name_id.eq(TableKind::AssetModels),
                    asset_models::name.eq("lookup model"),
                ))
                .execute(connection)?;
            Ok(())
        })
        .expect("model");
    (replica, tenant, model)
}

fn insert_declaration(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    resource: Uuid,
    table: TableKind,
    kind: &str,
    storage: ValueStorage,
    model: Option<(&Tenant, Uuid)>,
) -> QueryResult<Uuid> {
    let declaration = Uuid::new_v4();
    let organization = tenant.organization();
    insert_into(value_declarations::table)
        .values((
            value_declarations::namespace_id.eq(tenant.namespace()),
            value_declarations::id.eq(declaration),
            value_declarations::organization_namespace_id.eq(organization.namespace_id),
            value_declarations::organization_id.eq(organization.id),
            value_declarations::owner_namespace_id.eq(tenant.namespace()),
            value_declarations::owner_id.eq(resource),
            value_declarations::table_name_id.eq(table),
            value_declarations::value_kind_id.eq(kind),
            value_declarations::storage_id.eq(storage),
            value_declarations::minimum_float.eq((kind == "number").then_some(1.0)),
            value_declarations::maximum_float.eq((kind == "number").then_some(100.0)),
            value_declarations::maximum_length.eq((storage == ValueStorage::Text
                && !matches!(kind, "choice" | "molecular_formula"))
            .then_some(4096)),
            value_declarations::minimum_integer.eq((kind == "integer").then_some(i64::MIN)),
            value_declarations::maximum_integer.eq((kind == "integer").then_some(i64::MAX)),
            value_declarations::clock_checked.eq((kind == "instant").then_some(false)),
            value_declarations::asset_model_namespace_id
                .eq(model.map(|(owner, _)| owner.namespace())),
            value_declarations::asset_model_id.eq(model.map(|(_, identifier)| identifier)),
            value_declarations::asset_model_organization_namespace_id
                .eq(model.map(|(owner, _)| owner.organization().namespace_id)),
            value_declarations::asset_model_organization_id
                .eq(model.map(|(owner, _)| owner.organization().id)),
            value_declarations::role_id
                .eq(matches!(kind, "asset" | "asset_collection").then_some("input")),
            value_declarations::requires_asset.eq((kind == "asset").then_some(false)),
            value_declarations::minimum_count.eq((kind == "asset_collection").then_some(0)),
            value_declarations::maximum_count.eq((kind == "asset_collection").then_some(8)),
            value_declarations::shortfall_fails.eq((kind == "asset_collection").then_some(false)),
        ))
        .execute(connection)?;
    Ok(declaration)
}

fn insert_property(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    model: Uuid,
    kind: &str,
    storage: ValueStorage,
) -> QueryResult<Uuid> {
    let declaration = insert_declaration(
        connection,
        tenant,
        model,
        TableKind::ModelPropertyDeclarations,
        kind,
        storage,
        matches!(kind, "asset" | "asset_model" | "asset_collection").then_some((tenant, model)),
    )?;
    insert_into(model_property_declarations::table)
        .values((
            model_property_declarations::namespace_id.eq(tenant.namespace()),
            model_property_declarations::id.eq(declaration),
            model_property_declarations::model_namespace_id.eq(tenant.namespace()),
            model_property_declarations::model_id.eq(model),
            model_property_declarations::name.eq(kind),
            model_property_declarations::organization_namespace_id
                .eq(tenant.organization().namespace_id),
            model_property_declarations::organization_id.eq(tenant.organization().id),
        ))
        .execute(connection)?;
    Ok(declaration)
}

/// Inserts one row of the model closure, which the server derives from
/// `parent_model_id`.
fn insert_ancestor(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    descendant: Uuid,
    ancestor: Uuid,
    parent: Option<Uuid>,
) -> QueryResult<usize> {
    let organization = tenant.organization();
    insert_into(asset_model_ancestors::table)
        .values((
            asset_model_ancestors::descendant_model_namespace_id.eq(tenant.namespace()),
            asset_model_ancestors::descendant_model_id.eq(descendant),
            asset_model_ancestors::ancestor_model_namespace_id.eq(tenant.namespace()),
            asset_model_ancestors::ancestor_model_id.eq(ancestor),
            asset_model_ancestors::organization_namespace_id.eq(organization.namespace_id),
            asset_model_ancestors::organization_id.eq(organization.id),
            asset_model_ancestors::parent_model_namespace_id.eq(parent.map(|_| tenant.namespace())),
            asset_model_ancestors::parent_model_id.eq(parent),
        ))
        .execute(connection)
}

enum Payload<'a> {
    Text(&'a str),
    Identifier(Uuid),
    Point(&'a GeographyValue),
}

fn store_property(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    model: Uuid,
    declaration: Uuid,
    payload: Payload<'_>,
) -> QueryResult<Uuid> {
    store_property_of(connection, tenant, model, (model, declaration), payload)
}

/// Stores `payload` on `model` for the property `declaration` of `declaring`.
fn store_property_of(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    model: Uuid,
    (declaring, declaration): (Uuid, Uuid),
    payload: Payload<'_>,
) -> QueryResult<Uuid> {
    let value = Uuid::new_v4();
    let organization = tenant.organization();
    let (kind, storage, maximum_length) = value_declarations::table
        .find((tenant.namespace(), declaring, tenant.namespace(), declaration))
        .select((
            value_declarations::value_kind_id,
            value_declarations::storage_id,
            value_declarations::maximum_length,
        ))
        .first::<(String, ValueStorage, Option<i32>)>(connection)?;
    let (text, identifier, point) = match payload {
        Payload::Text(text) => (Some(text), None, None),
        Payload::Identifier(identifier) => (None, Some(identifier), None),
        Payload::Point(point) => (None, None, Some(point)),
    };
    insert_into(values::table)
        .values((
            values::namespace_id.eq(tenant.namespace()),
            values::id.eq(value),
            values::organization_namespace_id.eq(organization.namespace_id),
            values::organization_id.eq(organization.id),
            values::resource_namespace_id.eq(tenant.namespace()),
            values::resource_id.eq(model),
            values::table_name_id.eq(TableKind::ModelPropertyValues),
            values::declaration_namespace_id.eq(tenant.namespace()),
            values::declaration_id.eq(declaration),
            values::declaration_owner_namespace_id.eq(tenant.namespace()),
            values::declaration_owner_id.eq(declaring),
            values::value_kind_id.eq(kind),
            values::storage_id.eq(storage),
            values::maximum_length.eq(maximum_length),
            values::text_value.eq(text),
            values::uuid_value.eq(identifier),
            values::point_value.eq(point),
        ))
        .execute(connection)?;
    insert_into(model_property_values::table)
        .values((
            model_property_values::namespace_id.eq(tenant.namespace()),
            model_property_values::id.eq(value),
            model_property_values::organization_namespace_id.eq(organization.namespace_id),
            model_property_values::organization_id.eq(organization.id),
            model_property_values::asset_model_namespace_id.eq(tenant.namespace()),
            model_property_values::asset_model_id.eq(model),
            model_property_values::declaration_namespace_id.eq(tenant.namespace()),
            model_property_values::declaration_id.eq(declaration),
            model_property_values::declaration_model_namespace_id.eq(tenant.namespace()),
            model_property_values::declaration_model_id.eq(declaring),
        ))
        .execute(connection)?;
    Ok(value)
}

/// Row T1.
#[test]
fn kinds_name_their_storage() {
    let mut replica = Replica::new();
    let kinds = value_kinds::table
        .order(value_kinds::id)
        .select((value_kinds::id, value_kinds::storage_id))
        .load::<(String, ValueStorage)>(replica.connection())
        .expect("kinds");
    let expected = [
        ("asset", ValueStorage::Asset),
        ("asset_collection", ValueStorage::AssetCollection),
        ("asset_model", ValueStorage::AssetModel),
        ("boolean", ValueStorage::Boolean),
        ("choice", ValueStorage::Text),
        ("instant", ValueStorage::Instant),
        ("integer", ValueStorage::Integer),
        ("json", ValueStorage::Text),
        ("molecular_formula", ValueStorage::Text),
        ("number", ValueStorage::Float),
        ("point", ValueStorage::Point),
        ("text", ValueStorage::Text),
        ("uuid", ValueStorage::Uuid),
    ];
    assert!(kinds.iter().map(|(kind, storage)| (kind.as_str(), *storage)).eq(expected));
}

/// Row T2.
#[test]
fn later_kind_uses_text_storage() {
    let (mut replica, tenant, model) = lookup_replica();
    let value = replica
        .deliver(|connection| {
            insert_into(value_kinds::table)
                .values((
                    value_kinds::id.eq("external_code"),
                    value_kinds::storage_id.eq(ValueStorage::Text),
                ))
                .execute(connection)?;
            let declaration =
                insert_property(connection, &tenant, model, "external_code", ValueStorage::Text)?;
            store_property(connection, &tenant, model, declaration, Payload::Text("ABC-123"))
        })
        .expect("later text kind");
    assert_eq!(
        values::table
            .find((tenant.namespace(), model, tenant.namespace(), value))
            .select(values::text_value)
            .first::<Option<String>>(replica.connection())
            .expect("text")
            .as_deref(),
        Some("ABC-123")
    );
}

/// Row T4.
#[test]
fn external_identifier_round_trips() {
    let (mut replica, tenant, model) = lookup_replica();
    let identifier = Uuid::new_v4();
    let value = replica
        .deliver(|connection| {
            let declaration =
                insert_property(connection, &tenant, model, "uuid", ValueStorage::Uuid)?;
            store_property(connection, &tenant, model, declaration, Payload::Identifier(identifier))
        })
        .expect("external identifier");
    assert_eq!(
        values::table
            .find((tenant.namespace(), model, tenant.namespace(), value))
            .select(values::uuid_value)
            .first::<Option<Uuid>>(replica.connection())
            .expect("identifier"),
        Some(identifier)
    );
}

fn insert_template(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    name: &str,
) -> QueryResult<Uuid> {
    let template = Uuid::new_v4();
    let organization = tenant.organization();
    let project = tenant.project();
    insert_resource(connection, tenant, template)?;
    insert_into(procedure_templates::table)
        .values((
            procedure_templates::namespace_id.eq(tenant.namespace()),
            procedure_templates::id.eq(template),
            procedure_templates::organization_namespace_id.eq(organization.namespace_id),
            procedure_templates::organization_id.eq(organization.id),
            procedure_templates::project_namespace_id.eq(project.namespace_id),
            procedure_templates::project_id.eq(project.id),
            procedure_templates::table_name_id.eq(TableKind::ProcedureTemplates),
            procedure_templates::name.eq(name),
            procedure_templates::first_version_namespace_id.eq(tenant.namespace()),
            procedure_templates::first_version_id.eq(template),
            procedure_templates::live_namespace_id.eq(tenant.namespace()),
            procedure_templates::live_id.eq(template),
        ))
        .execute(connection)?;
    insert_into(procedure_template_parameters::table)
        .values((
            procedure_template_parameters::namespace_id.eq(tenant.namespace()),
            procedure_template_parameters::id.eq(Uuid::new_v4()),
            procedure_template_parameters::organization_namespace_id.eq(organization.namespace_id),
            procedure_template_parameters::organization_id.eq(organization.id),
            procedure_template_parameters::procedure_template_namespace_id.eq(tenant.namespace()),
            procedure_template_parameters::procedure_template_id.eq(template),
            procedure_template_parameters::name.eq("note"),
            procedure_template_parameters::value_kind_id.eq("number"),
            procedure_template_parameters::quantity_kind_id.eq("ratio"),
            procedure_template_parameters::required.eq(false),
        ))
        .execute(connection)?;
    Ok(template)
}

fn insert_variable(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    template: Uuid,
    name: &str,
    kind: &str,
    storage: ValueStorage,
) -> QueryResult<Uuid> {
    let variable = insert_declaration(
        connection,
        tenant,
        template,
        TableKind::ProcedureTemplateVariables,
        kind,
        storage,
        None,
    )?;
    insert_variable_row(connection, tenant, template, variable, name)
}

fn insert_variable_row(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    template: Uuid,
    variable: Uuid,
    name: &str,
) -> QueryResult<Uuid> {
    insert_into(procedure_template_variables::table)
        .values((
            procedure_template_variables::namespace_id.eq(tenant.namespace()),
            procedure_template_variables::id.eq(variable),
            procedure_template_variables::procedure_template_namespace_id.eq(tenant.namespace()),
            procedure_template_variables::procedure_template_id.eq(template),
            procedure_template_variables::name.eq(name),
            procedure_template_variables::direction_id.eq("input"),
            procedure_template_variables::organization_namespace_id
                .eq(tenant.organization().namespace_id),
            procedure_template_variables::organization_id.eq(tenant.organization().id),
        ))
        .execute(connection)?;
    Ok(variable)
}

struct RuleRead {
    parent: Uuid,
    child: Uuid,
    child_variable: Uuid,
    step: Uuid,
    rule: Uuid,
}

/// Inserts the step `step` of `parent`, iterating `collection` when one is
/// given.
fn insert_step(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    parent: Uuid,
    step: Uuid,
    position: i32,
    collection: Option<Uuid>,
) -> QueryResult<usize> {
    let organization = tenant.organization();
    insert_into(procedure_template_steps::table)
        .values((
            procedure_template_steps::namespace_id.eq(tenant.namespace()),
            procedure_template_steps::id.eq(step),
            procedure_template_steps::organization_namespace_id.eq(organization.namespace_id),
            procedure_template_steps::organization_id.eq(organization.id),
            procedure_template_steps::parent_template_namespace_id.eq(tenant.namespace()),
            procedure_template_steps::parent_template_id.eq(parent),
            procedure_template_steps::name.eq(format!("step {position}")),
            procedure_template_steps::position.eq(position),
            procedure_template_steps::for_each_variable_namespace_id
                .eq(collection.map(|_| tenant.namespace())),
            procedure_template_steps::for_each_variable_id.eq(collection),
        ))
        .execute(connection)
}

/// Lists `child` as the alternative at `position` of `step` of `parent`.
fn insert_alternative(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    step: Uuid,
    parent: Uuid,
    child: Uuid,
    position: i32,
) -> QueryResult<usize> {
    let organization = tenant.organization();
    insert_into(procedure_template_step_alternatives::table)
        .values((
            procedure_template_step_alternatives::step_namespace_id.eq(tenant.namespace()),
            procedure_template_step_alternatives::step_id.eq(step),
            procedure_template_step_alternatives::organization_namespace_id
                .eq(organization.namespace_id),
            procedure_template_step_alternatives::organization_id.eq(organization.id),
            procedure_template_step_alternatives::parent_template_namespace_id
                .eq(tenant.namespace()),
            procedure_template_step_alternatives::parent_template_id.eq(parent),
            procedure_template_step_alternatives::child_template_namespace_id
                .eq(tenant.namespace()),
            procedure_template_step_alternatives::child_template_id.eq(child),
            procedure_template_step_alternatives::child_template_organization_namespace_id
                .eq(organization.namespace_id),
            procedure_template_step_alternatives::child_template_organization_id
                .eq(organization.id),
            procedure_template_step_alternatives::position.eq(position),
        ))
        .execute(connection)
}

fn insert_rule_read(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    model: Uuid,
    kind: &str,
    storage: ValueStorage,
) -> QueryResult<RuleRead> {
    let parent = insert_template(connection, tenant, "stored kind")?;
    let child = insert_template(connection, tenant, "consumer")?;
    let child_variable = insert_variable(connection, tenant, child, "argument", kind, storage)?;
    let input = insert_asset_variable(connection, tenant, child, model, "input", true)?;
    update(procedure_templates::table.find((tenant.namespace(), child)))
        .set(procedure_templates::state_id.eq("published"))
        .execute(connection)?;
    let batch = insert_asset_variable(connection, tenant, parent, model, "batch", true)?;
    insert_variable(connection, tenant, parent, "stored", kind, storage)?;
    let readable =
        insert_variable(connection, tenant, parent, "readable", "boolean", ValueStorage::Boolean)?;
    update(value_declarations::table.find((
        tenant.namespace(),
        parent,
        tenant.namespace(),
        readable,
    )))
    .set(value_declarations::default_boolean.eq(true))
    .execute(connection)?;
    let organization = tenant.organization();
    let step = Uuid::new_v4();
    let rule = Uuid::new_v4();
    insert_into(procedure_template_rules::table)
        .values((
            procedure_template_rules::namespace_id.eq(tenant.namespace()),
            procedure_template_rules::id.eq(rule),
            procedure_template_rules::organization_namespace_id.eq(organization.namespace_id),
            procedure_template_rules::organization_id.eq(organization.id),
            procedure_template_rules::procedure_template_namespace_id.eq(tenant.namespace()),
            procedure_template_rules::procedure_template_id.eq(parent),
            procedure_template_rules::expression.eq("stored IS NOT NULL"),
        ))
        .execute(connection)?;
    insert_into(procedure_template_rule_reads::table)
        .values((
            procedure_template_rule_reads::namespace_id.eq(tenant.namespace()),
            procedure_template_rule_reads::id.eq(Uuid::new_v4()),
            procedure_template_rule_reads::organization_namespace_id.eq(organization.namespace_id),
            procedure_template_rule_reads::organization_id.eq(organization.id),
            procedure_template_rule_reads::procedure_template_namespace_id.eq(tenant.namespace()),
            procedure_template_rule_reads::procedure_template_id.eq(parent),
            procedure_template_rule_reads::rule_namespace_id.eq(tenant.namespace()),
            procedure_template_rule_reads::rule_id.eq(rule),
            procedure_template_rule_reads::name.eq("stored"),
        ))
        .execute(connection)?;
    insert_step(connection, tenant, parent, step, 0, Some(batch))?;
    update(procedure_template_steps::table.find((
        tenant.namespace(),
        parent,
        tenant.namespace(),
        step,
    )))
    .set((
        procedure_template_steps::failure_rule_namespace_id.eq(tenant.namespace()),
        procedure_template_steps::failure_rule_id.eq(rule),
    ))
    .execute(connection)?;
    insert_alternative(connection, tenant, step, parent, child, 0)?;
    insert_call_binding(connection, tenant, step, parent, child, (child, input), (parent, batch))?;
    insert_failure_default(connection, tenant, parent)?;
    Ok(RuleRead { parent, child, child_variable, step, rule })
}

fn assert_publication_refused(replica: &mut Replica, tenant: &Tenant, rule: &RuleRead) {
    assert_message(
        replica
            .write(|connection| {
                update(procedure_templates::table.find((tenant.namespace(), rule.parent)))
                    .set(procedure_templates::state_id.eq("published"))
                    .execute(connection)
            })
            .expect_err("unreadable kind"),
        "Failure rule of step step 0 of procedure template stored kind reads stored, whose kind no rule reads",
    );
    replica
        .deliver(|connection| {
            update(
                procedure_template_rule_reads::table
                    .filter(procedure_template_rule_reads::rule_namespace_id.eq(tenant.namespace()))
                    .filter(procedure_template_rule_reads::rule_id.eq(rule.rule)),
            )
            .set(procedure_template_rule_reads::name.eq("readable"))
            .execute(connection)?;
            update(procedure_template_rules::table.find((
                tenant.namespace(),
                rule.parent,
                tenant.namespace(),
                rule.rule,
            )))
            .set(procedure_template_rules::expression.eq("readable"))
            .execute(connection)?;
            Ok(())
        })
        .expect("boolean read");
    replica
        .write(|connection| {
            update(procedure_templates::table.find((tenant.namespace(), rule.parent)))
                .set(procedure_templates::state_id.eq("published"))
                .execute(connection)
        })
        .expect("publish boolean read");
    assert_eq!(
        procedure_templates::table
            .find((tenant.namespace(), rule.parent))
            .select(procedure_templates::state_id)
            .first::<String>(replica.connection())
            .expect("state"),
        "published"
    );
}

/// Rows T5 and T34.
#[test]
fn point_is_stored_but_not_read_by_rules() {
    let (mut replica, tenant, model) = lookup_replica();
    let point = GeographyValue(Geometry::Point(Point::new(9.0, 45.0)));
    let (value, rule) = replica
        .deliver(|connection| {
            let declaration =
                insert_property(connection, &tenant, model, "point", ValueStorage::Point)?;
            let value =
                store_property(connection, &tenant, model, declaration, Payload::Point(&point))?;
            Ok((value, insert_rule_read(connection, &tenant, model, "point", ValueStorage::Point)?))
        })
        .expect("point and rule");
    assert_eq!(
        values::table
            .find((tenant.namespace(), model, tenant.namespace(), value))
            .select(values::point_value)
            .first::<Option<GeographyValue>>(replica.connection())
            .expect("point"),
        Some(point)
    );
    assert_publication_refused(&mut replica, &tenant, &rule);
}

/// Rows T6 and T34.
#[test]
fn uuid_is_stored_but_not_read_by_rules() {
    let (mut replica, tenant, model) = lookup_replica();
    let identifier = Uuid::new_v4();
    let (value, rule) = replica
        .deliver(|connection| {
            let declaration =
                insert_property(connection, &tenant, model, "uuid", ValueStorage::Uuid)?;
            let value = store_property(
                connection,
                &tenant,
                model,
                declaration,
                Payload::Identifier(identifier),
            )?;
            Ok((value, insert_rule_read(connection, &tenant, model, "uuid", ValueStorage::Uuid)?))
        })
        .expect("identifier and rule");
    assert_eq!(
        values::table
            .find((tenant.namespace(), model, tenant.namespace(), value))
            .select(values::uuid_value)
            .first::<Option<Uuid>>(replica.connection())
            .expect("identifier"),
        Some(identifier)
    );
    assert_publication_refused(&mut replica, &tenant, &rule);
}

/// Row T400.
#[test]
fn json_uses_text_storage() {
    let mut replica = Replica::new();
    assert_eq!(
        value_kinds::table
            .find("json")
            .select(value_kinds::storage_id)
            .first::<ValueStorage>(replica.connection())
            .expect("JSON storage"),
        ValueStorage::Text
    );
    let storages = value_kinds::table
        .select(value_kinds::storage_id)
        .distinct()
        .load::<ValueStorage>(replica.connection())
        .expect("storages");
    assert_eq!(storages.len(), 10);
}

/// Row T401.
#[test]
fn json_properties_and_fixed_arguments_are_not_rule_inputs() {
    let (mut replica, tenant, model) = lookup_replica();
    let document = r#"{"gradient":[10,20]}"#;
    let (property, argument, rule) = replica
        .deliver(|connection| {
            let declaration =
                insert_property(connection, &tenant, model, "json", ValueStorage::Text)?;
            let property =
                store_property(connection, &tenant, model, declaration, Payload::Text(document))?;
            let rule = insert_rule_read(connection, &tenant, model, "json", ValueStorage::Text)?;
            let argument = Uuid::new_v4();
            let organization = tenant.organization();
            insert_into(values::table)
                .values((
                    values::namespace_id.eq(tenant.namespace()),
                    values::id.eq(argument),
                    values::organization_namespace_id.eq(organization.namespace_id),
                    values::organization_id.eq(organization.id),
                    values::resource_namespace_id.eq(tenant.namespace()),
                    values::resource_id.eq(rule.parent),
                    values::table_name_id.eq(TableKind::ProcedureTemplateArgumentValues),
                    values::declaration_namespace_id.eq(tenant.namespace()),
                    values::declaration_id.eq(rule.child_variable),
                    values::declaration_owner_namespace_id.eq(tenant.namespace()),
                    values::declaration_owner_id.eq(rule.child),
                    values::value_kind_id.eq("json"),
                    values::storage_id.eq(ValueStorage::Text),
                    values::maximum_length.eq(4096),
                    values::text_value.eq(document),
                ))
                .execute(connection)?;
            insert_into(procedure_template_argument_values::table)
                .values((
                    procedure_template_argument_values::namespace_id.eq(tenant.namespace()),
                    procedure_template_argument_values::id.eq(argument),
                    procedure_template_argument_values::organization_namespace_id
                        .eq(organization.namespace_id),
                    procedure_template_argument_values::organization_id.eq(organization.id),
                    procedure_template_argument_values::parent_template_namespace_id
                        .eq(tenant.namespace()),
                    procedure_template_argument_values::parent_template_id.eq(rule.parent),
                    procedure_template_argument_values::step_namespace_id.eq(tenant.namespace()),
                    procedure_template_argument_values::step_id.eq(rule.step),
                    procedure_template_argument_values::child_template_namespace_id
                        .eq(tenant.namespace()),
                    procedure_template_argument_values::child_template_id.eq(rule.child),
                    procedure_template_argument_values::child_variable_namespace_id
                        .eq(tenant.namespace()),
                    procedure_template_argument_values::child_variable_id.eq(rule.child_variable),
                ))
                .execute(connection)?;
            Ok((property, argument, rule))
        })
        .expect("JSON values");
    for (owner, identifier) in [(model, property), (rule.parent, argument)] {
        assert_eq!(
            values::table
                .find((tenant.namespace(), owner, tenant.namespace(), identifier))
                .select(values::text_value)
                .first::<Option<String>>(replica.connection())
                .expect("JSON")
                .as_deref(),
            Some(document)
        );
    }
    assert_publication_refused(&mut replica, &tenant, &rule);
}

/// Row T402.
#[test]
fn origin_presences_include_hidden() {
    let mut replica = Replica::new();
    assert_eq!(
        origin_presences::table
            .order(origin_presences::id)
            .select(origin_presences::id)
            .load::<String>(replica.connection())
            .expect("presences"),
        ["forbidden", "hidden", "required"]
    );
}

/// Row T403.
#[test]
fn catalog_functions_state_their_use() {
    let mut replica = Replica::new();
    for usage in ["constraint", "derived", "recipe_condition", "containment_condition"] {
        replica
            .deliver(|connection| {
                insert_into(catalog_functions::table)
                    .values((
                        catalog_functions::id.eq(usage),
                        catalog_functions::owner_namespace_id.eq(Uuid::new_v4()),
                        catalog_functions::owner_id.eq(Uuid::new_v4()),
                        catalog_functions::result_kind_id.eq("boolean"),
                        catalog_functions::use_id.eq(usage),
                        catalog_functions::label.eq("Example"),
                        catalog_functions::description.eq("Example function."),
                    ))
                    .execute(connection)
            })
            .expect("catalog function");
        assert_eq!(
            catalog_functions::table
                .find(usage)
                .select((
                    catalog_functions::use_id,
                    catalog_functions::label,
                    catalog_functions::description
                ))
                .first::<(String, String, String)>(replica.connection())
                .expect("catalog labels"),
            (usage.to_owned(), "Example".to_owned(), "Example function.".to_owned())
        );
    }
}

fn insert_parameter(connection: &mut SqliteConnection) -> QueryResult<(Uuid, Uuid, Uuid, Uuid)> {
    let namespace =
        "bc3cf2e2-768c-4af9-bf86-65f23378a212".parse::<Uuid>().expect("catalog namespace");
    let identifier = Uuid::new_v4();
    let owner = Uuid::new_v4();
    insert_into(catalog_functions::table)
        .values((
            catalog_functions::id.eq("bounded_count"),
            catalog_functions::owner_namespace_id.eq(namespace),
            catalog_functions::owner_id.eq(owner),
            catalog_functions::result_kind_id.eq("boolean"),
            catalog_functions::use_id.eq("constraint"),
            catalog_functions::label.eq("Bounded count"),
            catalog_functions::description.eq("Accepts a count."),
        ))
        .execute(connection)?;
    insert_into(value_declarations::table)
        .values((
            value_declarations::owner_namespace_id.eq(namespace),
            value_declarations::owner_id.eq(owner),
            value_declarations::namespace_id.eq(namespace),
            value_declarations::id.eq(identifier),
            value_declarations::table_name_id.eq(TableKind::CatalogFunctionParameters),
            value_declarations::value_kind_id.eq("number"),
            value_declarations::storage_id.eq(ValueStorage::Float),
            value_declarations::minimum_float.eq(1.0),
            value_declarations::maximum_float.eq(100.0),
        ))
        .execute(connection)?;
    insert_into(catalog_function_parameters::table)
        .values((
            catalog_function_parameters::owner_namespace_id.eq(namespace),
            catalog_function_parameters::owner_id.eq(owner),
            catalog_function_parameters::namespace_id.eq(namespace),
            catalog_function_parameters::id.eq(identifier),
            catalog_function_parameters::catalog_function_id.eq("bounded_count"),
            catalog_function_parameters::position.eq(1),
            catalog_function_parameters::name.eq("count"),
            catalog_function_parameters::label.eq("Count"),
            catalog_function_parameters::description.eq("A positive count."),
            catalog_function_parameters::value_kind_id.eq("number"),
            catalog_function_parameters::unit_text.eq(""),
            catalog_function_parameters::unit_rule_id.eq("any"),
            catalog_function_parameters::ratio_scale.eq(false),
        ))
        .execute(connection)?;
    Ok((namespace, owner, namespace, identifier))
}

/// Row T404.
#[test]
fn only_number_parameters_hold_number_bounds() {
    let mut replica = Replica::new();
    let key = replica.deliver(insert_parameter).expect("number parameter");
    assert_eq!(
        value_declarations::table
            .find(key)
            .select((value_declarations::minimum_float, value_declarations::maximum_float))
            .first::<(Option<f64>, Option<f64>)>(replica.connection())
            .expect("bounds"),
        (Some(1.0), Some(100.0))
    );
    for (minimum, maximum) in [(Some(1.0), None), (None, Some(100.0))] {
        assert_message(
            replica
                .deliver(|connection| {
                    update(value_declarations::table.find(key))
                        .set((
                            value_declarations::value_kind_id.eq("text"),
                            value_declarations::storage_id.eq(ValueStorage::Text),
                            value_declarations::minimum_float.eq(minimum),
                            value_declarations::maximum_float.eq(maximum),
                        ))
                        .execute(connection)
                })
                .expect_err("text parameter bound"),
            "value_declarations_number_columns",
        );
    }
}

fn publish_template(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    template: Uuid,
) -> QueryResult<usize> {
    update(procedure_templates::table.find((tenant.namespace(), template)))
        .set(procedure_templates::state_id.eq("published"))
        .execute(connection)
}

fn insert_asset_variable(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    template: Uuid,
    model: Uuid,
    name: &str,
    collection: bool,
) -> QueryResult<Uuid> {
    let (kind, storage) = if collection {
        ("asset_collection", ValueStorage::AssetCollection)
    } else {
        ("asset", ValueStorage::Asset)
    };
    let variable = insert_declaration(
        connection,
        tenant,
        template,
        TableKind::ProcedureTemplateVariables,
        kind,
        storage,
        Some((tenant, model)),
    )?;
    insert_variable_row(connection, tenant, template, variable, name)
}

fn insert_call_binding(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    step: Uuid,
    parent: Uuid,
    child: Uuid,
    (input_owner, input): (Uuid, Uuid),
    (batch_owner, batch): (Uuid, Uuid),
) -> QueryResult<usize> {
    let organization = tenant.organization();
    let (
        asset_model_namespace_id,
        asset_model_id,
        role_id,
        child_value_kind_id,
        child_direction_id,
        child_name,
        always_has_a_value,
    ) = value_declarations::table
        .find((tenant.namespace(), input_owner, tenant.namespace(), input))
        .inner_join(
            procedure_template_variables::table.on(procedure_template_variables::namespace_id
                .eq(value_declarations::namespace_id)
                .and(procedure_template_variables::id.eq(value_declarations::id))
                .and(
                    procedure_template_variables::procedure_template_namespace_id
                        .eq(value_declarations::owner_namespace_id),
                )
                .and(
                    procedure_template_variables::procedure_template_id
                        .eq(value_declarations::owner_id),
                )),
        )
        .select((
            value_declarations::asset_model_namespace_id,
            value_declarations::asset_model_id,
            value_declarations::role_id,
            value_declarations::value_kind_id,
            procedure_template_variables::direction_id,
            procedure_template_variables::name,
            diesel::dsl::not(value_declarations::nullable)
                .or(value_declarations::default_float.is_not_null())
                .or(value_declarations::default_integer.is_not_null())
                .or(value_declarations::default_boolean.is_not_null())
                .or(value_declarations::default_text.is_not_null()),
        ))
        .first::<(Option<Uuid>, Option<Uuid>, Option<String>, String, String, String, bool)>(
            connection,
        )?;
    let child_empty_output_name =
        (child_direction_id == "output" && !always_has_a_value).then_some(child_name);
    let (
        parent_value_kind_id,
        batch_asset_model_namespace_id,
        batch_asset_model_id,
        batch_asset_model_organization_namespace_id,
        batch_asset_model_organization_id,
    ) = value_declarations::table
        .find((tenant.namespace(), batch_owner, tenant.namespace(), batch))
        .select((
            value_declarations::value_kind_id,
            value_declarations::asset_model_namespace_id,
            value_declarations::asset_model_id,
            value_declarations::asset_model_organization_namespace_id,
            value_declarations::asset_model_organization_id,
        ))
        .first::<(String, Option<Uuid>, Option<Uuid>, Option<Uuid>, Option<Uuid>)>(connection)?;
    let binds_element =
        child_value_kind_id == "asset" && parent_value_kind_id == "asset_collection";
    insert_into(procedure_template_call_bindings::table)
        .values((
            procedure_template_call_bindings::namespace_id.eq(tenant.namespace()),
            procedure_template_call_bindings::id.eq(Uuid::new_v4()),
            procedure_template_call_bindings::organization_namespace_id
                .eq(organization.namespace_id),
            procedure_template_call_bindings::organization_id.eq(organization.id),
            procedure_template_call_bindings::step_namespace_id.eq(tenant.namespace()),
            procedure_template_call_bindings::step_id.eq(step),
            procedure_template_call_bindings::parent_template_namespace_id.eq(tenant.namespace()),
            procedure_template_call_bindings::parent_template_id.eq(parent),
            procedure_template_call_bindings::child_template_namespace_id.eq(tenant.namespace()),
            procedure_template_call_bindings::child_template_id.eq(child),
            procedure_template_call_bindings::child_template_organization_namespace_id
                .eq(organization.namespace_id),
            procedure_template_call_bindings::child_template_organization_id.eq(organization.id),
            procedure_template_call_bindings::child_variable_namespace_id.eq(tenant.namespace()),
            procedure_template_call_bindings::child_variable_id.eq(input),
            procedure_template_call_bindings::child_direction_id.eq(child_direction_id),
            procedure_template_call_bindings::child_value_kind_id.eq(child_value_kind_id),
            procedure_template_call_bindings::parent_value_kind_id.eq(parent_value_kind_id),
            procedure_template_call_bindings::batch_asset_model_namespace_id
                .eq(binds_element.then_some(batch_asset_model_namespace_id).flatten()),
            procedure_template_call_bindings::batch_asset_model_id
                .eq(binds_element.then_some(batch_asset_model_id).flatten()),
            procedure_template_call_bindings::batch_asset_model_organization_namespace_id
                .eq(binds_element.then_some(batch_asset_model_organization_namespace_id).flatten()),
            procedure_template_call_bindings::batch_asset_model_organization_id
                .eq(binds_element.then_some(batch_asset_model_organization_id).flatten()),
            procedure_template_call_bindings::child_has_asset_model.eq(asset_model_id.is_some()),
            procedure_template_call_bindings::child_has_role.eq(role_id.is_some()),
            procedure_template_call_bindings::child_asset_model_namespace_id
                .eq(asset_model_namespace_id),
            procedure_template_call_bindings::child_asset_model_id.eq(asset_model_id),
            procedure_template_call_bindings::child_role_id.eq(role_id),
            procedure_template_call_bindings::child_empty_output_name.eq(child_empty_output_name),
            procedure_template_call_bindings::parent_variable_namespace_id.eq(tenant.namespace()),
            procedure_template_call_bindings::parent_variable_id.eq(batch),
        ))
        .execute(connection)
}

struct LoadTemplate {
    parent: Uuid,
    child: Uuid,
    input: Uuid,
    batch: Uuid,
    steps: [Uuid; 3],
}

fn insert_load_template(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    model: Uuid,
) -> QueryResult<LoadTemplate> {
    let suffix = Uuid::new_v4();
    let parent = insert_template(connection, tenant, &format!("load {suffix}"))?;
    let child = insert_template(connection, tenant, &format!("load consumer {suffix}"))?;
    let input = insert_asset_variable(connection, tenant, child, model, "input", true)?;
    publish_template(connection, tenant, child)?;
    let batch = insert_asset_variable(connection, tenant, parent, model, "batch", true)?;
    let steps = [Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4()];
    for (position, step) in (0_i32..).zip(steps) {
        insert_step(connection, tenant, parent, step, position, Some(batch))?;
        insert_alternative(connection, tenant, step, parent, child, 0)?;
        insert_call_binding(
            connection,
            tenant,
            step,
            parent,
            child,
            (child, input),
            (parent, batch),
        )?;
    }
    Ok(LoadTemplate { parent, child, input, batch, steps })
}

#[expect(clippy::too_many_arguments, reason = "each argument is one column of the statement")]
fn insert_statement(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    template: Uuid,
    covered: Option<Uuid>,
    case: &str,
    action: &str,
    instruction: Option<&str>,
    action_step: Option<Uuid>,
) -> QueryResult<Uuid> {
    let identifier = Uuid::new_v4();
    let organization = tenant.organization();
    insert_into(procedure_template_statements::table)
        .values((
            procedure_template_statements::namespace_id.eq(tenant.namespace()),
            procedure_template_statements::id.eq(identifier),
            procedure_template_statements::organization_namespace_id.eq(organization.namespace_id),
            procedure_template_statements::organization_id.eq(organization.id),
            procedure_template_statements::procedure_template_namespace_id.eq(tenant.namespace()),
            procedure_template_statements::procedure_template_id.eq(template),
            procedure_template_statements::step_namespace_id
                .eq(covered.map(|_| tenant.namespace())),
            procedure_template_statements::step_id.eq(covered),
            procedure_template_statements::case_id.eq(case),
            procedure_template_statements::action_id.eq(action),
            procedure_template_statements::instruction.eq(instruction),
            procedure_template_statements::statement_step_namespace_id
                .eq(action_step.map(|_| tenant.namespace())),
            procedure_template_statements::statement_step_id.eq(action_step),
        ))
        .execute(connection)?;
    Ok(identifier)
}

/// States that `template` does nothing for a sample that fails a step.
fn insert_failure_default(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    template: Uuid,
) -> QueryResult<Uuid> {
    insert_statement(connection, tenant, template, None, "failure", "nothing", None, None)
}

/// Rows T48 and T150.
#[test]
fn collection_callees_bind_exactly_one_input() {
    for count in [0, 2] {
        let (mut replica, tenant, model) = lookup_replica();
        let fixture = replica
            .deliver(|connection| {
                let fixture = insert_load_template(connection, &tenant, model)?;
                insert_failure_default(connection, &tenant, fixture.parent)?;
                Ok(fixture)
            })
            .expect("load");
        replica
            .deliver(|connection| {
                if count == 0 {
                    diesel::delete(
                        procedure_template_call_bindings::table
                            .filter(procedure_template_call_bindings::step_id.eq(fixture.steps[0])),
                    )
                    .execute(connection)?;
                } else {
                    let input = insert_asset_variable(
                        connection,
                        &tenant,
                        fixture.child,
                        model,
                        "second",
                        true,
                    )?;
                    insert_call_binding(
                        connection,
                        &tenant,
                        fixture.steps[0],
                        fixture.parent,
                        fixture.child,
                        (fixture.child, input),
                        (fixture.parent, fixture.batch),
                    )?;
                }
                Ok(())
            })
            .expect("flow inputs");
        assert_message(
            replica
                .write(|connection| publish_template(connection, &tenant, fixture.parent))
                .expect_err("flow input count"),
            "does not bind exactly one input to its collection",
        );
        replica
            .deliver(|connection| {
                diesel::delete(
                    procedure_template_call_bindings::table
                        .filter(procedure_template_call_bindings::step_id.eq(fixture.steps[0])),
                )
                .execute(connection)?;
                insert_call_binding(
                    connection,
                    &tenant,
                    fixture.steps[0],
                    fixture.parent,
                    fixture.child,
                    (fixture.child, fixture.input),
                    (fixture.parent, fixture.batch),
                )
            })
            .expect("one input");
        replica
            .write(|connection| publish_template(connection, &tenant, fixture.parent))
            .expect("one flow input");
    }
}

/// Row T152.
#[test]
fn load_input_roles_are_compatible() {
    let (mut replica, tenant, model) = lookup_replica();
    let fixture = replica
        .deliver(|connection| {
            let fixture = insert_load_template(connection, &tenant, model)?;
            insert_failure_default(connection, &tenant, fixture.parent)?;
            Ok(fixture)
        })
        .expect("load");
    replica
        .deliver(|connection| {
            update(value_declarations::table.find((
                tenant.namespace(),
                fixture.child,
                tenant.namespace(),
                fixture.input,
            )))
            .set(value_declarations::role_id.eq("instrument"))
            .execute(connection)?;
            update(
                procedure_template_call_bindings::table
                    .filter(procedure_template_call_bindings::child_variable_id.eq(fixture.input)),
            )
            .set(procedure_template_call_bindings::child_role_id.eq("instrument"))
            .execute(connection)
        })
        .expect("instrument input");
    assert_message(
        replica
            .write(|connection| publish_template(connection, &tenant, fixture.parent))
            .expect_err("incompatible role"),
        "binding roles are incompatible",
    );
    replica
        .deliver(|connection| {
            update(value_declarations::table.find((
                tenant.namespace(),
                fixture.child,
                tenant.namespace(),
                fixture.input,
            )))
            .set(value_declarations::role_id.eq("input"))
            .execute(connection)?;
            update(
                procedure_template_call_bindings::table
                    .filter(procedure_template_call_bindings::child_variable_id.eq(fixture.input)),
            )
            .set(procedure_template_call_bindings::child_role_id.eq("input"))
            .execute(connection)
        })
        .expect("input role");
    replica
        .write(|connection| publish_template(connection, &tenant, fixture.parent))
        .expect("compatible role");
}

const MILLIGRAMS: (&str, &str, &str) = ("mass", "kg", "mg");

/// Declares a nullable number variable of `template` in `direction`, of the
/// quantity kind, UCUM code and unit of `unit`.
fn insert_number_variable(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    template: Uuid,
    name: &str,
    direction: &str,
    unit: (&str, &str, &str),
) -> QueryResult<Uuid> {
    let variable =
        insert_variable(connection, tenant, template, name, "number", ValueStorage::Float)?;
    set_unit(connection, tenant, template, variable, unit)?;
    update(value_declarations::table.find((
        tenant.namespace(),
        template,
        tenant.namespace(),
        variable,
    )))
    .set(value_declarations::nullable.eq(true))
    .execute(connection)?;
    update(procedure_template_variables::table.find((
        tenant.namespace(),
        template,
        tenant.namespace(),
        variable,
    )))
    .set(procedure_template_variables::direction_id.eq(direction))
    .execute(connection)?;
    Ok(variable)
}

/// Gives the number `variable` the quantity kind, UCUM code and unit of `unit`.
fn set_unit(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    template: Uuid,
    variable: Uuid,
    (quantity, code, unit): (&str, &str, &str),
) -> QueryResult<usize> {
    update(value_declarations::table.find((
        tenant.namespace(),
        template,
        tenant.namespace(),
        variable,
    )))
    .set((
        value_declarations::quantity_kind_id.eq(quantity),
        value_declarations::ucum_code.eq(code),
        value_declarations::unit.eq(unit),
    ))
    .execute(connection)
}

/// Inserts a rule of `template` reading each of `names`.
fn insert_rule(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    template: Uuid,
    names: &[&str],
) -> QueryResult<Uuid> {
    let rule = Uuid::new_v4();
    let organization = tenant.organization();
    insert_into(procedure_template_rules::table)
        .values((
            procedure_template_rules::namespace_id.eq(tenant.namespace()),
            procedure_template_rules::id.eq(rule),
            procedure_template_rules::organization_namespace_id.eq(organization.namespace_id),
            procedure_template_rules::organization_id.eq(organization.id),
            procedure_template_rules::procedure_template_namespace_id.eq(tenant.namespace()),
            procedure_template_rules::procedure_template_id.eq(template),
            procedure_template_rules::expression.eq(names.join(" > ")),
        ))
        .execute(connection)?;
    for name in names {
        insert_read(connection, tenant, template, rule, name)?;
    }
    Ok(rule)
}

fn insert_read(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    template: Uuid,
    rule: Uuid,
    name: &str,
) -> QueryResult<usize> {
    let organization = tenant.organization();
    insert_into(procedure_template_rule_reads::table)
        .values((
            procedure_template_rule_reads::namespace_id.eq(tenant.namespace()),
            procedure_template_rule_reads::id.eq(Uuid::new_v4()),
            procedure_template_rule_reads::organization_namespace_id.eq(organization.namespace_id),
            procedure_template_rule_reads::organization_id.eq(organization.id),
            procedure_template_rule_reads::procedure_template_namespace_id.eq(tenant.namespace()),
            procedure_template_rule_reads::procedure_template_id.eq(template),
            procedure_template_rule_reads::rule_namespace_id.eq(tenant.namespace()),
            procedure_template_rule_reads::rule_id.eq(rule),
            procedure_template_rule_reads::name.eq(name),
        ))
        .execute(connection)
}

fn insert_number_pair(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    template: Uuid,
    rule: Uuid,
    left: &str,
    right: &str,
) -> QueryResult<usize> {
    let organization = tenant.organization();
    insert_into(procedure_template_rule_number_pairs::table)
        .values((
            procedure_template_rule_number_pairs::namespace_id.eq(tenant.namespace()),
            procedure_template_rule_number_pairs::id.eq(Uuid::new_v4()),
            procedure_template_rule_number_pairs::organization_namespace_id
                .eq(organization.namespace_id),
            procedure_template_rule_number_pairs::organization_id.eq(organization.id),
            procedure_template_rule_number_pairs::procedure_template_namespace_id
                .eq(tenant.namespace()),
            procedure_template_rule_number_pairs::procedure_template_id.eq(template),
            procedure_template_rule_number_pairs::rule_namespace_id.eq(tenant.namespace()),
            procedure_template_rule_number_pairs::rule_id.eq(rule),
            procedure_template_rule_number_pairs::left_name.eq(left),
            procedure_template_rule_number_pairs::right_name.eq(right),
        ))
        .execute(connection)
}

/// Makes `rule` the failure rule of `step`.
fn set_failure_rule(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    parent: Uuid,
    step: Uuid,
    rule: Option<Uuid>,
) -> QueryResult<usize> {
    update(procedure_template_steps::table.find((
        tenant.namespace(),
        parent,
        tenant.namespace(),
        step,
    )))
    .set((
        procedure_template_steps::failure_rule_namespace_id.eq(rule.map(|_| tenant.namespace())),
        procedure_template_steps::failure_rule_id.eq(rule),
    ))
    .execute(connection)
}

/// Guards the alternative at `position` of `step` with `rule`.
fn set_alternative_rule(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    step: Uuid,
    position: i32,
    rule: Option<Uuid>,
) -> QueryResult<usize> {
    update(
        procedure_template_step_alternatives::table
            .filter(procedure_template_step_alternatives::step_id.eq(step))
            .filter(procedure_template_step_alternatives::position.eq(position)),
    )
    .set((
        procedure_template_step_alternatives::rule_namespace_id
            .eq(rule.map(|_| tenant.namespace())),
        procedure_template_step_alternatives::rule_id.eq(rule),
    ))
    .execute(connection)
}

fn insert_edge(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    parent: Uuid,
    (predecessor, predecessor_position): (Uuid, i32),
    (successor, successor_position): (Uuid, i32),
) -> QueryResult<usize> {
    let organization = tenant.organization();
    insert_into(procedure_template_step_edges::table)
        .values((
            procedure_template_step_edges::predecessor_step_namespace_id.eq(tenant.namespace()),
            procedure_template_step_edges::predecessor_step_id.eq(predecessor),
            procedure_template_step_edges::successor_step_namespace_id.eq(tenant.namespace()),
            procedure_template_step_edges::successor_step_id.eq(successor),
            procedure_template_step_edges::parent_template_namespace_id.eq(tenant.namespace()),
            procedure_template_step_edges::parent_template_id.eq(parent),
            procedure_template_step_edges::organization_namespace_id.eq(organization.namespace_id),
            procedure_template_step_edges::organization_id.eq(organization.id),
            procedure_template_step_edges::predecessor_position.eq(predecessor_position),
            procedure_template_step_edges::successor_position.eq(successor_position),
        ))
        .execute(connection)
}

/// The template `protocol`, whose two steps call the published `weigh` on each
/// element of `batch`.
struct Body {
    parent: Uuid,
    child: Uuid,
    input: Uuid,
    mass: Uuid,
    batch: Uuid,
    tissue: Uuid,
    steps: [Uuid; 2],
}

fn insert_body(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    model: Uuid,
) -> QueryResult<Body> {
    let parent = insert_template(connection, tenant, "protocol")?;
    let child = insert_template(connection, tenant, "weigh")?;
    let input = insert_asset_variable(connection, tenant, child, model, "input", true)?;
    let mass = insert_required_number(connection, tenant, child, "mass", "output")?;
    publish_template(connection, tenant, child)?;
    let batch = insert_asset_variable(connection, tenant, parent, model, "batch", true)?;
    let tissue = insert_number_variable(connection, tenant, parent, "tissue", "local", MILLIGRAMS)?;
    update(value_declarations::table.find((
        tenant.namespace(),
        parent,
        tenant.namespace(),
        tissue,
    )))
    .set(value_declarations::nullable.eq(false))
    .execute(connection)?;
    let steps = [Uuid::new_v4(), Uuid::new_v4()];
    for (position, step) in (0_i32..).zip(steps) {
        insert_step(connection, tenant, parent, step, position, Some(batch))?;
        insert_alternative(connection, tenant, step, parent, child, 0)?;
        insert_call_binding(
            connection,
            tenant,
            step,
            parent,
            child,
            (child, input),
            (parent, batch),
        )?;
    }
    insert_failure_default(connection, tenant, parent)?;
    Ok(Body { parent, child, input, mass, batch, tissue, steps })
}

/// Inserts and publishes the template `name` with the collection `input` over
/// `model` and the output `mass`.
fn insert_second_callee(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    model: Uuid,
    name: &str,
) -> QueryResult<(Uuid, Uuid)> {
    let callee = insert_template(connection, tenant, name)?;
    let input = insert_asset_variable(connection, tenant, callee, model, "input", true)?;
    insert_number_variable(connection, tenant, callee, "mass", "output", MILLIGRAMS)?;
    publish_template(connection, tenant, callee)?;
    Ok((callee, input))
}

/// Rows T35, T36, T57, T62 and T372.
#[test]
fn rules_read_names_written_before_them() {
    let (mut replica, tenant, model) = lookup_replica();
    let (body, rule) = replica
        .deliver(|connection| {
            let body = insert_body(connection, &tenant, model)?;
            insert_edge(connection, &tenant, body.parent, (body.steps[0], 0), (body.steps[1], 1))?;
            let rule = insert_rule(connection, &tenant, body.parent, &["tissue"])?;
            set_failure_rule(connection, &tenant, body.parent, body.steps[1], Some(rule))?;
            Ok((body, rule))
        })
        .expect("rule reading tissue");
    let opening = "Failure rule of step step 1 of procedure template protocol reads";
    assert_message(
        replica
            .write(|connection| publish_template(connection, &tenant, body.parent))
            .expect_err("unwritten tissue"),
        &format!(
            "{opening} tissue, which no step writes on the path from the start of the template. Give tissue a default or a nullable type, bind it on that path, or move the rule."
        ),
    );
    let rename = |replica: &mut Replica, name: &'static str| {
        replica
            .deliver(|connection| {
                update(
                    procedure_template_rule_reads::table
                        .filter(procedure_template_rule_reads::rule_id.eq(rule)),
                )
                .set(procedure_template_rule_reads::name.eq(name))
                .execute(connection)
            })
            .expect("renamed read");
    };
    for (name, description) in
        [("absent", "undeclared name"), ("mass", "output of the callee that no binding hands up")]
    {
        rename(&mut replica, name);
        assert_message(
            replica
                .write(|connection| publish_template(connection, &tenant, body.parent))
                .expect_err(description),
            &format!("{opening} {name}, which the template does not declare"),
        );
    }
    rename(&mut replica, "tissue");
    replica
        .write(|connection| {
            insert_call_binding(
                connection,
                &tenant,
                body.steps[0],
                body.parent,
                body.child,
                (body.child, body.mass),
                (body.parent, body.tissue),
            )
        })
        .expect("tissue bound onward");
    let previous = replica
        .deliver(|connection| {
            let previous = insert_number_variable(
                connection,
                &tenant,
                body.parent,
                "previous tissue",
                "local",
                MILLIGRAMS,
            )?;
            update(value_declarations::table.find((
                tenant.namespace(),
                body.parent,
                tenant.namespace(),
                previous,
            )))
            .set(value_declarations::nullable.eq(false))
            .execute(connection)?;
            update(procedure_template_variables::table.find((
                tenant.namespace(),
                body.parent,
                tenant.namespace(),
                previous,
            )))
            .set((
                procedure_template_variables::previous_of_variable_namespace_id
                    .eq(tenant.namespace()),
                procedure_template_variables::previous_of_variable_id.eq(body.tissue),
            ))
            .execute(connection)?;
            insert_read(connection, &tenant, body.parent, rule, "previous tissue")?;
            Ok(previous)
        })
        .expect("previous tissue");
    assert_message(
        replica
            .write(|connection| publish_template(connection, &tenant, body.parent))
            .expect_err("previous value without a default"),
        &format!("{opening} previous tissue, which no step writes"),
    );
    for (nullable, default) in [(true, None), (false, Some(5.0))] {
        replica
            .deliver(|connection| {
                update(procedure_templates::table.find((tenant.namespace(), body.parent)))
                    .set(procedure_templates::state_id.eq("draft"))
                    .execute(connection)?;
                set_optional_value(connection, &tenant, body.parent, previous, nullable, default)
            })
            .expect("previous tissue of a first pass");
        replica
            .write(|connection| publish_template(connection, &tenant, body.parent))
            .expect("rule reads written names");
    }
}

/// Rows T37 and T50.
#[test]
fn called_templates_are_published() {
    let (mut replica, tenant, model) = lookup_replica();
    let (body, draft) = replica
        .deliver(|connection| {
            let body = insert_body(connection, &tenant, model)?;
            let draft = insert_template(connection, &tenant, "draft")?;
            insert_variable(connection, &tenant, draft, "note", "text", ValueStorage::Text)?;
            let step = Uuid::new_v4();
            insert_step(connection, &tenant, body.parent, step, 2, None)?;
            publish_template(connection, &tenant, draft)?;
            insert_alternative(connection, &tenant, step, body.parent, draft, 0)?;
            Ok((body, draft))
        })
        .expect("plain call of a published callee");
    replica
        .deliver(|connection| {
            update(procedure_templates::table.find((tenant.namespace(), draft)))
                .set(procedure_templates::state_id.eq("deprecated"))
                .execute(connection)
        })
        .expect("deprecated callee");
    replica
        .write(|connection| publish_template(connection, &tenant, body.parent))
        .expect("plain call of a published callee");
}

/// Row T38.
#[test]
fn edges_follow_positions() {
    let (mut replica, tenant, model) = lookup_replica();
    let body =
        replica.deliver(|connection| insert_body(connection, &tenant, model)).expect("protocol");
    assert_message(
        replica
            .write(|connection| {
                insert_edge(
                    connection,
                    &tenant,
                    body.parent,
                    (body.steps[1], 1),
                    (body.steps[0], 0),
                )
            })
            .expect_err("backward edge"),
        "procedure_template_step_edges_position_order",
    );
    replica
        .write(|connection| {
            insert_edge(connection, &tenant, body.parent, (body.steps[0], 0), (body.steps[1], 1))
        })
        .expect("forward edge");
}

/// Rows T40, T41, T42, T43, T63 and T424.
#[test]
fn bindings_join_two_frames_of_one_kind() {
    let (mut replica, tenant, model) = lookup_replica();
    let (body, other, other_mass, [spin, length, grams, second], remark) = replica
        .deliver(|connection| {
            let body = insert_body(connection, &tenant, model)?;
            let other = insert_template(connection, &tenant, "other")?;
            let other_mass =
                insert_number_variable(connection, &tenant, other, "mass", "output", MILLIGRAMS)?;
            publish_template(connection, &tenant, other)?;
            let spin = insert_number_variable(
                connection,
                &tenant,
                body.parent,
                "spin",
                "local",
                ("rotational_speed", "{rpm}", "{rpm}"),
            )?;
            let length = insert_number_variable(
                connection,
                &tenant,
                body.parent,
                "length",
                "local",
                ("length", "m", "km"),
            )?;
            let grams = insert_number_variable(
                connection,
                &tenant,
                body.parent,
                "grams",
                "local",
                ("mass", "kg", "g"),
            )?;
            let second = insert_number_variable(
                connection,
                &tenant,
                body.parent,
                "second tissue",
                "local",
                MILLIGRAMS,
            )?;
            let remark = insert_variable(
                connection,
                &tenant,
                body.parent,
                "remark",
                "text",
                ValueStorage::Text,
            )?;
            set_direction(connection, &tenant, body.parent, remark, "local")?;
            Ok((body, other, other_mass, [spin, length, grams, second], remark))
        })
        .expect("protocol");
    for (child, child_variable, parent_variable, expected) in [
        (
            other,
            (other, other_mass),
            (body.parent, body.tissue),
            "callee is not a step alternative",
        ),
        (
            body.child,
            (body.parent, body.tissue),
            (body.parent, body.tissue),
            "child variable belongs to another template",
        ),
        (
            body.child,
            (body.child, body.mass),
            (body.child, body.mass),
            "parent variable belongs to another template",
        ),
        (body.child, (body.child, body.mass), (body.parent, body.batch), "binding kinds differ"),
        (body.child, (body.child, body.mass), (body.parent, remark), "binding kinds differ"),
        (body.child, (body.child, body.mass), (body.parent, spin), "binding units differ"),
        (body.child, (body.child, body.mass), (body.parent, length), "binding units differ"),
    ] {
        assert_message(
            replica
                .write(|connection| {
                    insert_call_binding(
                        connection,
                        &tenant,
                        body.steps[0],
                        body.parent,
                        child,
                        child_variable,
                        parent_variable,
                    )
                })
                .expect_err(expected),
            expected,
        );
    }
    let mut bind_mass = |step: usize, variable| {
        replica.write(|connection| {
            insert_call_binding(
                connection,
                &tenant,
                body.steps[step],
                body.parent,
                body.child,
                (body.child, body.mass),
                (body.parent, variable),
            )
        })
    };
    bind_mass(0, body.tissue).expect("mass bound to tissue");
    let error = bind_mass(0, second).expect_err("output bound twice");
    assert!(
        matches!(error, Error::DatabaseError(DatabaseErrorKind::UniqueViolation, _)),
        "{error}"
    );
    bind_mass(1, grams).expect("mass in mg bound to a variable in g");
}

/// Rows T44, T45, T47 and T63.
#[test]
fn bindings_keep_roles_writers_and_collections() {
    let (mut replica, tenant, model) = lookup_replica();
    let (body, pick, sample, others, step) = replica
        .deliver(|connection| {
            let body = insert_body(connection, &tenant, model)?;
            let pick = insert_template(connection, &tenant, "pick")?;
            insert_asset_variable(connection, &tenant, pick, model, "input", true)?;
            let sample = insert_asset_variable(connection, &tenant, pick, model, "sample", false)?;
            publish_template(connection, &tenant, pick)?;
            let others =
                insert_asset_variable(connection, &tenant, body.parent, model, "others", true)?;
            let step = Uuid::new_v4();
            insert_step(connection, &tenant, body.parent, step, 2, Some(body.batch))?;
            insert_alternative(connection, &tenant, step, body.parent, pick, 0)?;
            diesel::delete(
                procedure_template_call_bindings::table
                    .filter(procedure_template_call_bindings::step_id.eq(body.steps[0])),
            )
            .execute(connection)?;
            update(
                procedure_template_call_bindings::table
                    .filter(
                        procedure_template_call_bindings::child_variable_namespace_id
                            .eq(tenant.namespace()),
                    )
                    .filter(procedure_template_call_bindings::child_variable_id.eq(body.input)),
            )
            .set(procedure_template_call_bindings::child_role_id.eq("instrument"))
            .execute(connection)?;
            update(value_declarations::table.find((
                tenant.namespace(),
                body.child,
                tenant.namespace(),
                body.input,
            )))
            .set(value_declarations::role_id.eq("instrument"))
            .execute(connection)?;
            Ok((body, pick, sample, others, step))
        })
        .expect("protocol");
    let bind = |replica: &mut Replica,
                step: Uuid,
                child: Uuid,
                child_variable: (Uuid, Uuid),
                parent_variable: (Uuid, Uuid)| {
        replica.write(|connection| {
            insert_call_binding(
                connection,
                &tenant,
                step,
                body.parent,
                child,
                child_variable,
                parent_variable,
            )
        })
    };
    assert_message(
        bind(
            &mut replica,
            body.steps[0],
            body.child,
            (body.child, body.input),
            (body.parent, body.batch),
        )
        .expect_err("instrument bound to an input"),
        "binding roles are incompatible",
    );
    bind(
        &mut replica,
        body.steps[0],
        body.child,
        (body.child, body.mass),
        (body.parent, body.tissue),
    )
    .expect("one writer");
    assert_message(
        bind(
            &mut replica,
            body.steps[1],
            body.child,
            (body.child, body.mass),
            (body.parent, body.tissue),
        )
        .expect_err("second writer"),
        "parent variable has multiple writers",
    );
    assert_message(
        bind(&mut replica, step, pick, (pick, sample), (body.parent, others))
            .expect_err("collection not iterated"),
        "collection is not iterated by this step",
    );
    bind(&mut replica, step, pick, (pick, sample), (body.parent, body.batch))
        .expect("element of the iterated collection");
    let error = bind(&mut replica, step, pick, (pick, sample), (body.parent, body.batch))
        .expect_err("sample bound twice");
    assert!(
        matches!(error, Error::DatabaseError(DatabaseErrorKind::UniqueViolation, _)),
        "{error}"
    );
}

/// Rows T49, T61 and T422.
#[test]
fn only_the_last_alternative_is_unguarded() {
    let (mut replica, tenant, model) = lookup_replica();
    let (body, rule) = replica
        .deliver(|connection| {
            let body = insert_body(connection, &tenant, model)?;
            let (callee, input) = insert_second_callee(connection, &tenant, model, "weigh again")?;
            insert_alternative(connection, &tenant, body.steps[0], body.parent, callee, 1)?;
            insert_call_binding(
                connection,
                &tenant,
                body.steps[0],
                body.parent,
                callee,
                (callee, input),
                (body.parent, body.batch),
            )?;
            let rule = insert_rule(connection, &tenant, body.parent, &["iteration"])?;
            Ok((body, rule))
        })
        .expect("two alternatives");
    assert_message(
        replica
            .write(|connection| publish_template(connection, &tenant, body.parent))
            .expect_err("unguarded first alternative"),
        "has a step whose alternative before the last carries no rule",
    );
    replica
        .deliver(|connection| {
            set_alternative_rule(connection, &tenant, body.steps[0], 0, Some(rule))?;
            set_alternative_rule(connection, &tenant, body.steps[0], 1, Some(rule))
        })
        .expect("both guarded");
    assert_message(
        replica
            .write(|connection| publish_template(connection, &tenant, body.parent))
            .expect_err("guarded last alternative"),
        "has a step whose last alternative carries a rule",
    );
    replica
        .deliver(|connection| set_alternative_rule(connection, &tenant, body.steps[0], 1, None))
        .expect("unguarded last alternative");
    replica
        .write(|connection| publish_template(connection, &tenant, body.parent))
        .expect("first alternative guarded by the iteration");
}

/// Row T422.
#[test]
fn repeated_steps_and_steps_with_alternatives_name_a_collection() {
    for repeated in [true, false] {
        let (mut replica, tenant, model) = lookup_replica();
        let body = replica
            .deliver(|connection| {
                let body = insert_body(connection, &tenant, model)?;
                if !repeated {
                    let (callee, _) =
                        insert_second_callee(connection, &tenant, model, "weigh again")?;
                    insert_alternative(connection, &tenant, body.steps[1], body.parent, callee, 1)?;
                    let rule = insert_rule(connection, &tenant, body.parent, &["iteration"])?;
                    set_alternative_rule(connection, &tenant, body.steps[1], 0, Some(rule))?;
                }
                update(procedure_template_steps::table.find((
                    tenant.namespace(),
                    body.parent,
                    tenant.namespace(),
                    body.steps[1],
                )))
                .set((
                    procedure_template_steps::for_each_variable_namespace_id.eq(None::<Uuid>),
                    procedure_template_steps::for_each_variable_id.eq(None::<Uuid>),
                    procedure_template_steps::repeated.eq(repeated),
                ))
                .execute(connection)?;
                Ok(body)
            })
            .expect("step without a collection");
        assert_message(
            replica
                .write(|connection| publish_template(connection, &tenant, body.parent))
                .expect_err("step without a collection"),
            "has an alternative or repeated step without a collection",
        );
    }
}

/// Row T423.
#[test]
fn empty_templates_are_refused() {
    let (mut replica, tenant, _) = lookup_replica();
    let template = replica
        .deliver(|connection| {
            let template = insert_template(connection, &tenant, "empty")?;
            diesel::delete(
                procedure_template_parameters::table
                    .filter(procedure_template_parameters::procedure_template_id.eq(template)),
            )
            .execute(connection)?;
            Ok(template)
        })
        .expect("empty template");
    assert_message(
        replica
            .write(|connection| publish_template(connection, &tenant, template))
            .expect_err("empty template"),
        &format!("procedure template {template} records nothing, having no variable and no step"),
    );
    replica
        .deliver(|connection| {
            insert_variable(connection, &tenant, template, "note", "text", ValueStorage::Text)
        })
        .expect("scalar variable");
    replica
        .write(|connection| publish_template(connection, &tenant, template))
        .expect("template holding a scalar variable");
}

/// Rows T426, T635 and T636.
#[test]
fn compared_numbers_share_one_unit() {
    let length = ("length", "m", "km");
    let speed = ("rotational_speed", "{rpm}", "{rpm}");
    for (buffer_unit, tissue_unit, refusal) in [
        (("mass", "kg", "g"), MILLIGRAMS, Some("compares buffer in g with tissue in mg")),
        (("length", "m", "1000.m"), length, None),
        (speed, speed, None),
        (("ratio", "%", "1"), speed, Some("compares buffer in 1 with tissue in {rpm}")),
    ] {
        let (mut replica, tenant, model) = lookup_replica();
        let body = replica
            .deliver(|connection| {
                let body = insert_body(connection, &tenant, model)?;
                set_unit(connection, &tenant, body.parent, body.tissue, tissue_unit)?;
                update(value_declarations::table.find((
                    tenant.namespace(),
                    body.parent,
                    tenant.namespace(),
                    body.tissue,
                )))
                .set(value_declarations::nullable.eq(true))
                .execute(connection)?;
                insert_number_variable(
                    connection,
                    &tenant,
                    body.parent,
                    "buffer",
                    "local",
                    buffer_unit,
                )?;
                let rule = insert_rule(connection, &tenant, body.parent, &["buffer", "tissue"])?;
                insert_number_pair(connection, &tenant, body.parent, rule, "buffer", "tissue")?;
                set_failure_rule(connection, &tenant, body.parent, body.steps[1], Some(rule))?;
                Ok(body)
            })
            .expect("rule comparing two numbers");
        let outcome =
            replica.write(|connection| publish_template(connection, &tenant, body.parent));
        match refusal {
            Some(refusal) => {
                assert_message(
                    outcome.expect_err(refusal),
                    &format!(
                        "Failure rule of step step 1 of procedure template protocol {refusal}"
                    ),
                )
            }
            None => {
                outcome.expect("numbers of one unit");
            }
        }
    }
}

/// Row T386.
#[test]
fn holder_chains_are_acyclic() {
    for indirect in [false, true] {
        let (mut replica, tenant, model) = lookup_replica();
        let (template, holder) = replica
            .deliver(|connection| {
                let template = insert_template(connection, &tenant, "holders")?;
                let holder =
                    insert_asset_variable(connection, &tenant, template, model, "holder", false)?;
                let target = if indirect {
                    let other = insert_asset_variable(
                        connection, &tenant, template, model, "other", false,
                    )?;
                    update(value_declarations::table.find((
                        tenant.namespace(),
                        template,
                        tenant.namespace(),
                        other,
                    )))
                    .set((
                        value_declarations::retrieved_from_declaration_namespace_id
                            .eq(tenant.namespace()),
                        value_declarations::retrieved_from_declaration_id.eq(holder),
                    ))
                    .execute(connection)?;
                    other
                } else {
                    holder
                };
                update(value_declarations::table.find((
                    tenant.namespace(),
                    template,
                    tenant.namespace(),
                    holder,
                )))
                .set((
                    value_declarations::placed_into_declaration_namespace_id.eq(tenant.namespace()),
                    value_declarations::placed_into_declaration_id.eq(target),
                ))
                .execute(connection)?;
                Ok((template, holder))
            })
            .expect("holder chain");
        assert_message(
            replica
                .write(|connection| publish_template(connection, &tenant, template))
                .expect_err("holder cycle"),
            "holder variable contains itself",
        );
        replica
            .deliver(|connection| {
                update(value_declarations::table.find((
                    tenant.namespace(),
                    template,
                    tenant.namespace(),
                    holder,
                )))
                .set((
                    value_declarations::placed_into_declaration_namespace_id.eq(None::<Uuid>),
                    value_declarations::placed_into_declaration_id.eq(None::<Uuid>),
                ))
                .execute(connection)
            })
            .expect("terminating chain");
        replica
            .write(|connection| publish_template(connection, &tenant, template))
            .expect("acyclic holders");
    }
}

/// A template with a collection and its rotor.
fn insert_holders(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    model: Uuid,
) -> QueryResult<[Uuid; 3]> {
    let template = insert_template(connection, tenant, "centrifugation")?;
    let rotor = insert_asset_variable(connection, tenant, template, model, "rotor", false)?;
    let samples = insert_asset_variable(connection, tenant, template, model, "samples", true)?;
    Ok([template, samples, rotor])
}

/// Places the assets of variable `samples` into those of `holder`.
fn place_into(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    template: Uuid,
    samples: Uuid,
    holder: Uuid,
) -> QueryResult<usize> {
    update(value_declarations::table.find((
        tenant.namespace(),
        template,
        tenant.namespace(),
        samples,
    )))
    .set((
        value_declarations::placed_into_declaration_namespace_id.eq(tenant.namespace()),
        value_declarations::placed_into_declaration_id.eq(holder),
    ))
    .execute(connection)
}

/// Row T385.
#[test]
fn holders_are_asset_variables_of_one_template() {
    for retrieved in [false, true] {
        let (mut replica, tenant, model) = lookup_replica();
        let template = replica
            .deliver(|connection| {
                let [template, samples, rotor] = insert_holders(connection, &tenant, model)?;
                if retrieved {
                    update(value_declarations::table.find((
                        tenant.namespace(),
                        template,
                        tenant.namespace(),
                        samples,
                    )))
                    .set((
                        value_declarations::retrieved_from_declaration_namespace_id
                            .eq(tenant.namespace()),
                        value_declarations::retrieved_from_declaration_id.eq(rotor),
                    ))
                    .execute(connection)?;
                } else {
                    place_into(connection, &tenant, template, samples, rotor)?;
                }
                Ok(template)
            })
            .expect("own holder");
        replica
            .write(|connection| publish_template(connection, &tenant, template))
            .expect("own holder");
    }
}

/// Runs the second step of `fixture` for the samples that fail its first one.
fn insert_failure_step(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    fixture: &LoadTemplate,
) -> QueryResult<Uuid> {
    insert_statement(
        connection,
        tenant,
        fixture.parent,
        Some(fixture.steps[0]),
        "failure",
        "step",
        None,
        Some(fixture.steps[1]),
    )
}

/// Row T64.
#[test]
fn statement_payload_matches_its_action() {
    let (mut replica, tenant, model) = lookup_replica();
    let fixture = replica
        .deliver(|connection| insert_load_template(connection, &tenant, model))
        .expect("load");
    for (action, instruction, step) in [
        ("instruction", None, None),
        ("step", None, None),
        ("nothing", Some("unexpected"), None),
        ("nothing", None, Some(fixture.steps[1])),
    ] {
        assert_message(
            replica
                .deliver(|connection| {
                    insert_statement(
                        connection,
                        &tenant,
                        fixture.parent,
                        None,
                        "failure",
                        action,
                        instruction,
                        step,
                    )
                })
                .expect_err("wrong payload"),
            "procedure_template_statements_action_payload",
        );
    }
    replica
        .deliver(|connection| {
            insert_statement(
                connection,
                &tenant,
                fixture.parent,
                None,
                "failure",
                "instruction",
                Some("Discard samples"),
                None,
            )?;
            insert_statement(
                connection,
                &tenant,
                fixture.parent,
                Some(fixture.steps[0]),
                "failure",
                "step",
                None,
                Some(fixture.steps[1]),
            )
        })
        .expect("instruction and step payloads");
}

fn assert_unique_statement(covered_step: bool) {
    let (mut replica, tenant, model) = lookup_replica();
    let fixture = replica
        .deliver(|connection| insert_load_template(connection, &tenant, model))
        .expect("load");
    let covered = covered_step.then_some(fixture.steps[0]);
    replica
        .deliver(|connection| {
            if covered_step {
                insert_statement(
                    connection,
                    &tenant,
                    fixture.parent,
                    None,
                    "failure",
                    "nothing",
                    None,
                    None,
                )?;
            }
            insert_statement(
                connection,
                &tenant,
                fixture.parent,
                covered,
                "failure",
                "nothing",
                None,
                None,
            )?;
            Ok(())
        })
        .expect("distinct coverage");
    let error = replica
        .deliver(|connection| {
            insert_statement(
                connection,
                &tenant,
                fixture.parent,
                covered,
                "failure",
                "nothing",
                None,
                None,
            )
        })
        .expect_err("duplicate case");
    assert!(
        matches!(error, Error::DatabaseError(DatabaseErrorKind::UniqueViolation, _)),
        "{error}"
    );
}

/// Row T66.
#[test]
fn template_statements_are_unique_by_case() {
    assert_unique_statement(false);
}

/// Row T67.
#[test]
fn step_statements_are_unique_by_case() {
    assert_unique_statement(true);
}

/// Row T70.
#[test]
fn explicit_no_action_satisfies_a_case() {
    let (mut replica, tenant, model) = lookup_replica();
    let fixture = replica
        .deliver(|connection| {
            let fixture = insert_load_template(connection, &tenant, model)?;
            insert_statement(
                connection,
                &tenant,
                fixture.parent,
                None,
                "failure",
                "nothing",
                None,
                None,
            )?;
            Ok(fixture)
        })
        .expect("explicit no action");
    replica
        .write(|connection| publish_template(connection, &tenant, fixture.parent))
        .expect("stated case");
}

/// Row T71.
#[test]
fn statement_steps_iterate_the_covered_collection() {
    let (mut replica, tenant, model) = lookup_replica();
    let fixture = replica
        .deliver(|connection| {
            let fixture = insert_load_template(connection, &tenant, model)?;
            insert_failure_step(connection, &tenant, &fixture)?;
            insert_failure_default(connection, &tenant, fixture.parent)?;
            let other = insert_asset_variable(
                connection,
                &tenant,
                fixture.parent,
                model,
                "other collection",
                true,
            )?;
            update(procedure_template_steps::table.find((
                tenant.namespace(),
                fixture.parent,
                tenant.namespace(),
                fixture.steps[1],
            )))
            .set(procedure_template_steps::for_each_variable_id.eq(other))
            .execute(connection)?;
            update(
                procedure_template_call_bindings::table
                    .filter(procedure_template_call_bindings::step_id.eq(fixture.steps[1])),
            )
            .set(procedure_template_call_bindings::parent_variable_id.eq(other))
            .execute(connection)?;
            Ok(fixture)
        })
        .expect("another collection");
    assert_message(
        replica
            .write(|connection| publish_template(connection, &tenant, fixture.parent))
            .expect_err("another collection"),
        "iterating another collection than step",
    );
    replica
        .deliver(|connection| {
            update(procedure_template_steps::table.find((
                tenant.namespace(),
                fixture.parent,
                tenant.namespace(),
                fixture.steps[1],
            )))
            .set(procedure_template_steps::for_each_variable_id.eq(fixture.batch))
            .execute(connection)?;
            update(
                procedure_template_call_bindings::table
                    .filter(procedure_template_call_bindings::step_id.eq(fixture.steps[1])),
            )
            .set(procedure_template_call_bindings::parent_variable_id.eq(fixture.batch))
            .execute(connection)
        })
        .expect("covered collection");
    replica
        .write(|connection| publish_template(connection, &tenant, fixture.parent))
        .expect("same collection");
}

/// Row T72.
#[test]
fn statement_steps_have_no_edges() {
    let (mut replica, tenant, model) = lookup_replica();
    let fixture = replica
        .deliver(|connection| {
            let fixture = insert_load_template(connection, &tenant, model)?;
            insert_failure_step(connection, &tenant, &fixture)?;
            insert_failure_default(connection, &tenant, fixture.parent)?;
            let organization = tenant.organization();
            insert_into(procedure_template_step_edges::table)
                .values((
                    procedure_template_step_edges::predecessor_step_namespace_id
                        .eq(tenant.namespace()),
                    procedure_template_step_edges::predecessor_step_id.eq(fixture.steps[0]),
                    procedure_template_step_edges::successor_step_namespace_id
                        .eq(tenant.namespace()),
                    procedure_template_step_edges::successor_step_id.eq(fixture.steps[1]),
                    procedure_template_step_edges::parent_template_namespace_id
                        .eq(tenant.namespace()),
                    procedure_template_step_edges::parent_template_id.eq(fixture.parent),
                    procedure_template_step_edges::organization_namespace_id
                        .eq(organization.namespace_id),
                    procedure_template_step_edges::organization_id.eq(organization.id),
                    procedure_template_step_edges::predecessor_position.eq(0),
                    procedure_template_step_edges::successor_position.eq(1),
                ))
                .execute(connection)?;
            Ok(fixture)
        })
        .expect("statement edge");
    assert_message(
        replica
            .write(|connection| publish_template(connection, &tenant, fixture.parent))
            .expect_err("statement edge"),
        "with an edge",
    );
    replica
        .deliver(|connection| {
            diesel::delete(
                procedure_template_step_edges::table
                    .filter(procedure_template_step_edges::parent_template_id.eq(fixture.parent)),
            )
            .execute(connection)
        })
        .expect("remove edge");
    replica
        .write(|connection| publish_template(connection, &tenant, fixture.parent))
        .expect("case routes samples");
}

/// Row T73.
#[test]
fn statements_do_not_cover_their_action_step() {
    let (mut replica, tenant, model) = lookup_replica();
    let (fixture, statement) = replica
        .deliver(|connection| {
            let fixture = insert_load_template(connection, &tenant, model)?;
            let statement = insert_failure_step(connection, &tenant, &fixture)?;
            insert_failure_default(connection, &tenant, fixture.parent)?;
            update(procedure_template_statements::table.find((
                tenant.namespace(),
                fixture.parent,
                tenant.namespace(),
                statement,
            )))
            .set(procedure_template_statements::step_id.eq(fixture.steps[1]))
            .execute(connection)?;
            Ok((fixture, statement))
        })
        .expect("self coverage");
    assert_message(
        replica
            .write(|connection| publish_template(connection, &tenant, fixture.parent))
            .expect_err("self coverage"),
        "covered by its own statement",
    );
    replica
        .deliver(|connection| {
            update(procedure_template_statements::table.find((
                tenant.namespace(),
                fixture.parent,
                tenant.namespace(),
                statement,
            )))
            .set(procedure_template_statements::step_id.eq(fixture.steps[0]))
            .execute(connection)
        })
        .expect("distinct covered step");
    replica
        .write(|connection| publish_template(connection, &tenant, fixture.parent))
        .expect("action outside coverage");
}

/// Row T377.
#[test]
fn model_property_names_are_unique() {
    let (mut replica, tenant, model) = lookup_replica();
    replica
        .deliver(|connection| {
            insert_property(connection, &tenant, model, "boolean", ValueStorage::Boolean)?;
            insert_property(connection, &tenant, model, "text", ValueStorage::Text)
        })
        .expect("different property names");
    let error = replica
        .deliver(|connection| {
            insert_property(connection, &tenant, model, "boolean", ValueStorage::Boolean)
        })
        .expect_err("duplicate property name");
    assert!(
        matches!(error, Error::DatabaseError(DatabaseErrorKind::UniqueViolation, _)),
        "{error}"
    );
}

/// Rows T378 and T417.
#[test]
fn property_names_are_free_along_the_model_line() {
    let (mut replica, tenant, model) = lookup_replica();
    replica
        .deliver(|connection| {
            insert_ancestor(connection, &tenant, model, model, None)?;
            insert_property(connection, &tenant, model, "boolean", ValueStorage::Boolean)
        })
        .expect("a model with a property");
    let descendant = Uuid::new_v4();
    replica
        .write(|connection| {
            insert_resource(connection, &tenant, descendant)?;
            let organization = tenant.organization();
            let project = tenant.project();
            insert_into(asset_models::table)
                .values((
                    asset_models::namespace_id.eq(tenant.namespace()),
                    asset_models::id.eq(descendant),
                    asset_models::organization_namespace_id.eq(organization.namespace_id),
                    asset_models::organization_id.eq(organization.id),
                    asset_models::project_namespace_id.eq(project.namespace_id),
                    asset_models::project_id.eq(project.id),
                    asset_models::table_name_id.eq(TableKind::AssetModels),
                    asset_models::name.eq("descendant"),
                    asset_models::parent_model_namespace_id.eq(tenant.namespace()),
                    asset_models::parent_model_id.eq(model),
                    asset_models::parent_model_organization_namespace_id
                        .eq(organization.namespace_id),
                    asset_models::parent_model_organization_id.eq(organization.id),
                ))
                .execute(connection)?;
            insert_property(connection, &tenant, descendant, "text", ValueStorage::Text)
        })
        .expect("descendant with a distinct property");
    assert_message(
        replica
            .write(|connection| {
                insert_property(connection, &tenant, descendant, "boolean", ValueStorage::Boolean)
            })
            .expect_err("inherited property name"),
        "property name is already inherited",
    );
    assert_message(
        replica
            .write(|connection| {
                insert_property(connection, &tenant, model, "text", ValueStorage::Text)
            })
            .expect_err("descendant property name"),
        "property name is already declared below",
    );
}

/// Rows T24, T25, T26, T28 and T29.
#[test]
fn asset_typing_uses_a_model_in_its_template() {
    let (mut replica, tenant, model) = lookup_replica();
    let (template, asset, typing) = replica
        .deliver(|connection| {
            let template = insert_template(connection, &tenant, "typed assets")?;
            let typing = insert_declaration(
                connection,
                &tenant,
                template,
                TableKind::ProcedureTemplateVariables,
                "asset_model",
                ValueStorage::AssetModel,
                Some((&tenant, model)),
            )?;
            insert_variable_row(connection, &tenant, template, typing, "model")?;
            let asset =
                insert_asset_variable(connection, &tenant, template, model, "sample", false)?;
            update(value_declarations::table.find((
                tenant.namespace(),
                template,
                tenant.namespace(),
                asset,
            )))
            .set((
                value_declarations::asset_model_namespace_id.eq(None::<Uuid>),
                value_declarations::asset_model_id.eq(None::<Uuid>),
                value_declarations::asset_model_organization_namespace_id.eq(None::<Uuid>),
                value_declarations::asset_model_organization_id.eq(None::<Uuid>),
                value_declarations::typing_declaration_namespace_id.eq(tenant.namespace()),
                value_declarations::typing_declaration_id.eq(typing),
            ))
            .execute(connection)?;
            Ok((template, asset, typing))
        })
        .expect("asset typed by its template model variable");
    assert_message(
        replica
            .deliver(|connection| {
                update(value_declarations::table.find((
                    tenant.namespace(),
                    template,
                    tenant.namespace(),
                    asset,
                )))
                .set((
                    value_declarations::asset_model_namespace_id.eq(tenant.namespace()),
                    value_declarations::asset_model_id.eq(model),
                    value_declarations::asset_model_organization_namespace_id
                        .eq(tenant.organization().namespace_id),
                    value_declarations::asset_model_organization_id.eq(tenant.organization().id),
                ))
                .execute(connection)
            })
            .expect_err("both typing sources"),
        "value_declarations_model_columns",
    );
    assert_message(
        replica
            .deliver(|connection| {
                update(value_declarations::table.find((
                    tenant.namespace(),
                    template,
                    tenant.namespace(),
                    typing,
                )))
                .set((
                    value_declarations::asset_model_namespace_id.eq(None::<Uuid>),
                    value_declarations::asset_model_id.eq(None::<Uuid>),
                    value_declarations::asset_model_organization_namespace_id.eq(None::<Uuid>),
                    value_declarations::asset_model_organization_id.eq(None::<Uuid>),
                    value_declarations::typing_declaration_namespace_id.eq(tenant.namespace()),
                    value_declarations::typing_declaration_id.eq(typing),
                ))
                .execute(connection)
            })
            .expect_err("model variable without a fixed model"),
        "value_declarations_model_columns",
    );
}

/// Rows T31, T32, T33 and T416.
#[test]
fn previous_variables_keep_kind_and_direction() {
    let (mut replica, tenant, _) = lookup_replica();
    let (template, source, previous, scalar) = replica
        .deliver(|connection| {
            let template = insert_template(connection, &tenant, "previous values")?;
            let source = insert_variable(
                connection,
                &tenant,
                template,
                "mass",
                "number",
                ValueStorage::Float,
            )?;
            let previous = insert_variable(
                connection,
                &tenant,
                template,
                "previous mass",
                "number",
                ValueStorage::Float,
            )?;
            let scalar = insert_variable(
                connection,
                &tenant,
                template,
                "flag",
                "boolean",
                ValueStorage::Boolean,
            )?;
            update(
                procedure_template_variables::table
                    .filter(
                        procedure_template_variables::procedure_template_namespace_id
                            .eq(tenant.namespace()),
                    )
                    .filter(procedure_template_variables::procedure_template_id.eq(template))
                    .filter(procedure_template_variables::namespace_id.eq(tenant.namespace()))
                    .filter(procedure_template_variables::id.eq_any([source, scalar])),
            )
            .set(procedure_template_variables::direction_id.eq("output"))
            .execute(connection)?;
            update(procedure_template_variables::table.find((
                tenant.namespace(),
                template,
                tenant.namespace(),
                previous,
            )))
            .set((
                procedure_template_variables::direction_id.eq("local"),
                procedure_template_variables::previous_of_variable_namespace_id
                    .eq(tenant.namespace()),
                procedure_template_variables::previous_of_variable_id.eq(source),
            ))
            .execute(connection)?;
            Ok((template, source, previous, scalar))
        })
        .expect("local follows an output of its kind and template");
    assert_message(
        replica
            .write(|connection| {
                update(procedure_template_variables::table.find((
                    tenant.namespace(),
                    template,
                    tenant.namespace(),
                    previous,
                )))
                .set(procedure_template_variables::previous_of_variable_id.eq(scalar))
                .execute(connection)
            })
            .expect_err("different kind"),
        "previous variable kind differs",
    );
    assert_message(
        replica
            .write(|connection| {
                update(procedure_template_variables::table.find((
                    tenant.namespace(),
                    template,
                    tenant.namespace(),
                    source,
                )))
                .set(procedure_template_variables::direction_id.eq("input"))
                .execute(connection)
            })
            .expect_err("input source"),
        "previous variable is an input or itself",
    );
    assert_message(
        replica
            .write(|connection| {
                update(procedure_template_variables::table.find((
                    tenant.namespace(),
                    template,
                    tenant.namespace(),
                    previous,
                )))
                .set(procedure_template_variables::previous_of_variable_id.eq(previous))
                .execute(connection)
            })
            .expect_err("self-reference"),
        "previous variable is an input or itself",
    );
}

fn insert_choice(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    model: Uuid,
    declaration: Uuid,
    text: &str,
    position: i32,
    default: bool,
) -> QueryResult<Uuid> {
    let choice = Uuid::new_v4();
    insert_into(aps::declaration_choices::table)
        .values((
            aps::declaration_choices::namespace_id.eq(tenant.namespace()),
            aps::declaration_choices::id.eq(choice),
            aps::declaration_choices::declaration_namespace_id.eq(tenant.namespace()),
            aps::declaration_choices::declaration_id.eq(declaration),
            aps::declaration_choices::resource_namespace_id.eq(tenant.namespace()),
            aps::declaration_choices::resource_id.eq(model),
            aps::declaration_choices::choice.eq(text),
            aps::declaration_choices::position.eq(position),
            aps::declaration_choices::is_default.eq(default),
            aps::declaration_choices::organization_namespace_id
                .eq(tenant.organization().namespace_id),
            aps::declaration_choices::organization_id.eq(tenant.organization().id),
        ))
        .execute(connection)?;
    Ok(choice)
}

macro_rules! choice_unique {
    ($(#[$documentation:meta])+ $name:ident, $change:expr) => {
        $(#[$documentation])+
        #[test]
        fn $name() {
            let (mut replica, tenant, model) = lookup_replica();
            let second = replica
                .deliver(|connection| {
                    let declaration =
                        insert_property(connection, &tenant, model, "choice", ValueStorage::Text)?;
                    insert_choice(connection, &tenant, model, declaration, "red", 1, true)?;
                    insert_choice(connection, &tenant, model, declaration, "green", 2, false)
                })
                .expect("distinct choices with one default");
            let error = replica
                .deliver(|connection| {
                    update(aps::declaration_choices::table.find((
                        tenant.namespace(),
                        model,
                        tenant.namespace(),
                        second,
                    )))
                    .set($change)
                    .execute(connection)
                })
                .expect_err("duplicate choice attribute");
            assert!(
                matches!(error, Error::DatabaseError(DatabaseErrorKind::UniqueViolation, _)),
                "{error}"
            );
        }
    };
}

choice_unique!(
    /// Rows T20, T23 and T416.
    choice_text_is_unique,
    aps::declaration_choices::choice.eq("red")
);
choice_unique!(
    /// Row T21.
    choice_positions_are_unique,
    aps::declaration_choices::position.eq(1)
);
choice_unique!(
    /// Row T22.
    choice_defaults_are_unique,
    aps::declaration_choices::is_default.eq(true)
);

/// Rows T8 and T9.
#[test]
fn names_are_local_to_templates() {
    let (mut replica, tenant, _) = lookup_replica();
    let template = replica
        .deliver(|connection| {
            let first = insert_template(connection, &tenant, "first")?;
            let second = insert_template(connection, &tenant, "second")?;
            insert_variable(connection, &tenant, first, "mass", "number", ValueStorage::Float)?;
            insert_variable(connection, &tenant, second, "mass", "number", ValueStorage::Float)?;
            Ok(first)
        })
        .expect("same name in different templates");
    let error = replica
        .deliver(|connection| {
            insert_variable(connection, &tenant, template, "mass", "number", ValueStorage::Float)
        })
        .expect_err("duplicate name in one template");
    assert!(
        matches!(error, Error::DatabaseError(DatabaseErrorKind::UniqueViolation, _)),
        "{error}"
    );
}

/// Rows T408 and T641.
#[test]
fn quantity_codes_are_strict_ucum() {
    let mut replica = Replica::new();
    for unit in ["m2", "m", "m.s", "s.m"] {
        replica
            .deliver(|connection| {
                insert_into(aps::quantity_kinds::table)
                    .values((
                        aps::quantity_kinds::id.eq(format!("strict_{unit}")),
                        aps::quantity_kinds::unit_symbol.eq(unit),
                        aps::quantity_kinds::ucum_code.eq(unit),
                    ))
                    .execute(connection)
            })
            .expect("strict UCUM code");
    }
    for unit in ["not_a_unit", "m+2", "m02", "m1", "(m)"] {
        assert_message(
            replica
                .deliver(|connection| {
                    insert_into(aps::quantity_kinds::table)
                        .values((
                            aps::quantity_kinds::id.eq("invalid"),
                            aps::quantity_kinds::unit_symbol.eq(unit),
                            aps::quantity_kinds::ucum_code.eq(unit),
                        ))
                        .execute(connection)
                })
                .expect_err("invalid UCUM code"),
            "quantity_kinds_ucum_code",
        );
    }
}

/// Rows T406, T409 and T641.
#[test]
fn number_units_accept_strict_spellings() {
    let (mut replica, tenant, model) = lookup_replica();
    let declaration = replica
        .deliver(|connection| {
            insert_property(connection, &tenant, model, "number", ValueStorage::Float)
        })
        .expect("number declaration");
    for unit in ["uL", "Cel", "mg/kg/min", "{rpm}", "m2", "m", "m.s", "s.m"] {
        replica
            .deliver(|connection| {
                update(value_declarations::table.find((
                    tenant.namespace(),
                    model,
                    tenant.namespace(),
                    declaration,
                )))
                .set(value_declarations::unit.eq(unit))
                .execute(connection)
            })
            .expect("strict UCUM unit");
    }
}

/// Row T407.
#[test]
fn number_units_match_named_kinds() {
    let (mut replica, tenant, model) = lookup_replica();
    let declaration = replica
        .deliver(|connection| {
            let declaration =
                insert_property(connection, &tenant, model, "number", ValueStorage::Float)?;
            update(value_declarations::table.find((
                tenant.namespace(),
                model,
                tenant.namespace(),
                declaration,
            )))
            .set((
                value_declarations::unit.eq("mg"),
                value_declarations::quantity_kind_id.eq("mass"),
                value_declarations::ucum_code.eq("kg"),
            ))
            .execute(connection)?;
            Ok(declaration)
        })
        .expect("mass in milligrams");
    assert_message(
        replica
            .deliver(|connection| {
                update(value_declarations::table.find((
                    tenant.namespace(),
                    model,
                    tenant.namespace(),
                    declaration,
                )))
                .set(value_declarations::unit.eq("s"))
                .execute(connection)
            })
            .expect_err("mass measured in seconds"),
        "value_declarations_unit_kind",
    );
}

/// Row T609.
#[test]
fn parameter_declarations_have_no_owner_and_are_readable() {
    let (mut replica, tenant, model) = lookup_replica();
    let key = replica
        .deliver(|connection| {
            let key = insert_parameter(connection)?;
            update(value_declarations::table.find(key))
                .set(value_declarations::unit.eq("mg"))
                .execute(connection)?;
            update(catalog_function_parameters::table.find(key))
                .set((
                    catalog_function_parameters::unit_text.eq("mg"),
                    catalog_function_parameters::unit_rule_id.eq("unit"),
                ))
                .execute(connection)?;
            Ok(key)
        })
        .expect("ownerless parameter declaration with its bounds and unit");
    let reader = replica.deliver(|connection| Ok(Tenant::insert(connection))).expect("reader");
    replica.act_as(Some(reader.user()));
    let declaration = value_declarations::table
        .find(key)
        .select((
            value_declarations::value_kind_id,
            value_declarations::minimum_float,
            value_declarations::maximum_float,
            value_declarations::unit,
            value_declarations::organization_namespace_id,
            value_declarations::organization_id,
        ))
        .first::<(String, Option<f64>, Option<f64>, Option<String>, Option<Uuid>, Option<Uuid>)>(
            replica.connection(),
        )
        .expect("catalog parameter without grants");
    assert_eq!(
        declaration,
        ("number".to_owned(), Some(1.0), Some(100.0), Some("mg".to_owned()), None, None)
    );
    assert_message(
        replica
            .deliver(|connection| {
                update(value_declarations::table.find(key))
                    .set((
                        value_declarations::organization_namespace_id
                            .eq(tenant.organization().namespace_id),
                        value_declarations::organization_id.eq(tenant.organization().id),
                    ))
                    .execute(connection)
            })
            .expect_err("owned catalog parameter"),
        "value_declarations_owner_presence",
    );
    let property = replica
        .deliver(|connection| {
            insert_property(connection, &tenant, model, "boolean", ValueStorage::Boolean)
        })
        .expect("owned property");
    assert_message(
        replica
            .deliver(|connection| {
                update(value_declarations::table.find((
                    tenant.namespace(),
                    model,
                    tenant.namespace(),
                    property,
                )))
                .set((
                    value_declarations::organization_namespace_id.eq(None::<Uuid>),
                    value_declarations::organization_id.eq(None::<Uuid>),
                ))
                .execute(connection)
            })
            .expect_err("ownerless property"),
        "value_declarations_owner_presence",
    );
    assert_message(
        replica
            .deliver(|connection| {
                let template = insert_template(connection, &tenant, "ownerless")?;
                let flag = insert_variable(
                    connection,
                    &tenant,
                    template,
                    "flag",
                    "boolean",
                    ValueStorage::Boolean,
                )?;
                update(value_declarations::table.find((
                    tenant.namespace(),
                    template,
                    tenant.namespace(),
                    flag,
                )))
                .set((
                    value_declarations::organization_namespace_id.eq(None::<Uuid>),
                    value_declarations::organization_id.eq(None::<Uuid>),
                ))
                .execute(connection)
            })
            .expect_err("ownerless variable"),
        "value_declarations_owner_presence",
    );
}

#[test]
fn deliveries_are_stored_as_sent() {
    let (mut replica, tenant, model) = lookup_replica();
    let ancestors = replica
        .deliver(|connection| {
            asset_model_ancestors::table
                .filter(asset_model_ancestors::descendant_model_id.eq(model))
                .count()
                .get_result::<i64>(connection)
        })
        .expect("model closure");
    assert_eq!(ancestors, 0, "the server sends the rows its triggers derive");
    replica
        .deliver(|connection| {
            insert_property(connection, &tenant, Uuid::new_v4(), "boolean", ValueStorage::Boolean)
        })
        .expect("a property delivered before its model");
}

/// Row T659.
#[test]
fn declarations_are_deleted_through_value_declarations() {
    let (mut replica, tenant, model) = lookup_replica();
    let (draft, draft_variable, published, published_variable, property, choice) = replica
        .deliver(|connection| {
            let draft = insert_template(connection, &tenant, "draft declarations")?;
            let draft_variable = insert_variable(
                connection,
                &tenant,
                draft,
                "flag",
                "boolean",
                ValueStorage::Boolean,
            )?;
            let published = insert_template(connection, &tenant, "published declarations")?;
            let published_variable = insert_variable(
                connection,
                &tenant,
                published,
                "flag",
                "boolean",
                ValueStorage::Boolean,
            )?;
            update(procedure_templates::table.find((tenant.namespace(), published)))
                .set(procedure_templates::state_id.eq("published"))
                .execute(connection)?;
            let property =
                insert_property(connection, &tenant, model, "boolean", ValueStorage::Boolean)?;
            let color = insert_property(connection, &tenant, model, "choice", ValueStorage::Text)?;
            let choice = insert_choice(connection, &tenant, model, color, "red", 1, true)?;
            Ok((draft, draft_variable, published, published_variable, property, choice))
        })
        .expect("declarations of two templates and of a model");
    let delete_declaration = |replica: &mut Replica, owner: Uuid, declaration: Uuid| {
        replica.write(|connection| {
            diesel::delete(value_declarations::table.find((
                tenant.namespace(),
                owner,
                tenant.namespace(),
                declaration,
            )))
            .execute(connection)
        })
    };
    assert_message(
        delete_declaration(&mut replica, published, published_variable)
            .expect_err("published template"),
        "is not a draft, so its definition cannot change",
    );
    for refused in [
        replica.write(|connection| {
            diesel::delete(procedure_template_variables::table.find((
                tenant.namespace(),
                draft,
                tenant.namespace(),
                draft_variable,
            )))
            .execute(connection)
        }),
        replica.write(|connection| {
            diesel::delete(model_property_declarations::table.find((
                tenant.namespace(),
                model,
                tenant.namespace(),
                property,
            )))
            .execute(connection)
        }),
        replica.write(|connection| {
            diesel::delete(aps::declaration_choices::table.find((
                tenant.namespace(),
                model,
                tenant.namespace(),
                choice,
            )))
            .execute(connection)
        }),
    ] {
        assert_message(
            refused.expect_err("a client deletes no row of a declaration's table"),
            "not authorized",
        );
    }
    let reader = replica
        .deliver(|connection| {
            let reader = Tenant::insert(connection);
            grant_reader(connection, &tenant, draft, reader.user())?;
            grant_reader(connection, &tenant, model, reader.user())?;
            Ok(reader)
        })
        .expect("reader of both owners");
    replica.act_as(Some(reader.user()));
    for (owner, declaration) in [(draft, draft_variable), (model, property)] {
        assert_eq!(
            delete_declaration(&mut replica, owner, declaration).expect("deletion by a reader"),
            0
        );
        assert_eq!(
            value_declarations::table
                .find((tenant.namespace(), owner, tenant.namespace(), declaration))
                .count()
                .get_result::<i64>(replica.connection())
                .expect("declaration the reader left"),
            1
        );
    }
    replica.act_as(Some(tenant.user()));
    delete_declaration(&mut replica, draft, draft_variable).expect("draft template");
    delete_declaration(&mut replica, model, property).expect("model");
    for (owner, declaration) in [(draft, draft_variable), (model, property)] {
        assert_eq!(
            value_declarations::table
                .find((tenant.namespace(), owner, tenant.namespace(), declaration))
                .count()
                .get_result::<i64>(replica.connection())
                .expect("declarations"),
            0
        );
    }
}

fn grant_reader(
    connection: &mut SqliteConnection,
    owner: &Tenant,
    resource: Uuid,
    reader: Uuid,
) -> QueryResult<usize> {
    grant(connection, owner, resource, reader, aps_authz_role::Role::Reader)
}

fn grant(
    connection: &mut SqliteConnection,
    owner: &Tenant,
    resource: Uuid,
    user: Uuid,
    role: aps_authz_role::Role,
) -> QueryResult<usize> {
    let kind = resources::table
        .find((owner.namespace(), resource))
        .select(resources::kind)
        .first::<ResourceKind>(connection)?;
    insert_into(aps::user_grants::table)
        .values((
            aps::user_grants::organization_namespace_id.eq(owner.organization().namespace_id),
            aps::user_grants::organization_id.eq(owner.organization().id),
            aps::user_grants::resource_namespace_id.eq(owner.namespace()),
            aps::user_grants::resource_id.eq(resource),
            aps::user_grants::resource_kind.eq(kind),
            aps::user_grants::user_id.eq(user),
            aps::user_grants::role.eq(role),
        ))
        .execute(connection)
}

/// A published callee of `owner` and a draft parent of `author` whose one step
/// calls it, each with a text variable.
struct SharedCallee {
    callee: Uuid,
    callee_variable: Uuid,
    parent: Uuid,
    parent_variable: Uuid,
    step: Uuid,
}

fn insert_shared_callee(
    connection: &mut SqliteConnection,
    owner: &Tenant,
    author: &Tenant,
) -> QueryResult<SharedCallee> {
    let callee = insert_template(connection, owner, "shared callee")?;
    let callee_variable =
        insert_variable(connection, owner, callee, "label", "text", ValueStorage::Text)?;
    publish_template(connection, owner, callee)?;
    let parent = insert_template(connection, author, "caller")?;
    let parent_variable =
        insert_variable(connection, author, parent, "label", "text", ValueStorage::Text)?;
    let step = Uuid::new_v4();
    insert_step(connection, author, parent, step, 0, None)?;
    insert_into(procedure_template_step_alternatives::table)
        .values((
            procedure_template_step_alternatives::step_namespace_id.eq(author.namespace()),
            procedure_template_step_alternatives::step_id.eq(step),
            procedure_template_step_alternatives::organization_namespace_id
                .eq(author.organization().namespace_id),
            procedure_template_step_alternatives::organization_id.eq(author.organization().id),
            procedure_template_step_alternatives::parent_template_namespace_id
                .eq(author.namespace()),
            procedure_template_step_alternatives::parent_template_id.eq(parent),
            procedure_template_step_alternatives::child_template_namespace_id.eq(owner.namespace()),
            procedure_template_step_alternatives::child_template_id.eq(callee),
            procedure_template_step_alternatives::child_template_organization_namespace_id
                .eq(owner.organization().namespace_id),
            procedure_template_step_alternatives::child_template_organization_id
                .eq(owner.organization().id),
            procedure_template_step_alternatives::position.eq(0),
        ))
        .execute(connection)?;
    Ok(SharedCallee { callee, callee_variable, parent, parent_variable, step })
}

fn bind_shared_callee(
    connection: &mut SqliteConnection,
    owner: &Tenant,
    author: &Tenant,
    shared: &SharedCallee,
) -> QueryResult<usize> {
    insert_into(procedure_template_call_bindings::table)
        .values((
            procedure_template_call_bindings::namespace_id.eq(author.namespace()),
            procedure_template_call_bindings::id.eq(Uuid::new_v4()),
            procedure_template_call_bindings::organization_namespace_id
                .eq(author.organization().namespace_id),
            procedure_template_call_bindings::organization_id.eq(author.organization().id),
            procedure_template_call_bindings::step_namespace_id.eq(author.namespace()),
            procedure_template_call_bindings::step_id.eq(shared.step),
            procedure_template_call_bindings::parent_template_namespace_id.eq(author.namespace()),
            procedure_template_call_bindings::parent_template_id.eq(shared.parent),
            procedure_template_call_bindings::child_template_namespace_id.eq(owner.namespace()),
            procedure_template_call_bindings::child_template_id.eq(shared.callee),
            procedure_template_call_bindings::child_template_organization_namespace_id
                .eq(owner.organization().namespace_id),
            procedure_template_call_bindings::child_template_organization_id
                .eq(owner.organization().id),
            procedure_template_call_bindings::child_variable_namespace_id.eq(owner.namespace()),
            procedure_template_call_bindings::child_variable_id.eq(shared.callee_variable),
            procedure_template_call_bindings::child_direction_id.eq("input"),
            procedure_template_call_bindings::child_value_kind_id.eq("text"),
            procedure_template_call_bindings::parent_value_kind_id.eq("text"),
            procedure_template_call_bindings::child_has_asset_model.eq(false),
            procedure_template_call_bindings::child_has_role.eq(false),
            procedure_template_call_bindings::parent_variable_namespace_id.eq(author.namespace()),
            procedure_template_call_bindings::parent_variable_id.eq(shared.parent_variable),
        ))
        .execute(connection)
}

/// Rows T661 and T662.
#[test]
fn bindings_read_an_unblocked_callee() {
    let (mut replica, owner, _) = lookup_replica();
    let (author, shared) = replica
        .deliver(|connection| {
            let author = Tenant::insert(connection);
            let shared = insert_shared_callee(connection, &owner, &author)?;
            Ok((author, shared))
        })
        .expect("a step calling a template of another organization");
    replica.act_as(Some(author.user()));
    assert_message(
        replica
            .write(|connection| bind_shared_callee(connection, &owner, &author, &shared))
            .expect_err("unreadable callee"),
        "new row violates row-level security policy",
    );
    replica
        .deliver(|connection| grant_reader(connection, &owner, shared.callee, author.user()))
        .expect("share callee");
    replica
        .deliver(|connection| {
            insert_into(aps::user_blocks::table)
                .values((
                    aps::user_blocks::organization_namespace_id
                        .eq(owner.organization().namespace_id),
                    aps::user_blocks::organization_id.eq(owner.organization().id),
                    aps::user_blocks::user_id.eq(author.user()),
                ))
                .execute(connection)
        })
        .expect("block author");
    assert_message(
        replica
            .write(|connection| bind_shared_callee(connection, &owner, &author, &shared))
            .expect_err("callee of a blocking organization"),
        "new row violates row-level security policy",
    );
    replica
        .deliver(|connection| {
            diesel::delete(
                aps::user_blocks::table
                    .filter(aps::user_blocks::user_id.eq(author.user()))
                    .filter(aps::user_blocks::organization_id.eq(owner.organization().id)),
            )
            .execute(connection)
        })
        .expect("unblock author");
    replica
        .write(|connection| bind_shared_callee(connection, &owner, &author, &shared))
        .expect("readable callee");
    assert_eq!(
        procedure_template_call_bindings::table
            .filter(procedure_template_call_bindings::step_id.eq(shared.step))
            .count()
            .get_result::<i64>(replica.connection())
            .expect("bindings"),
        1
    );
}

/// Row T418.
#[test]
fn model_declarations_require_model_reader_access() {
    let (mut replica, owner, model) = lookup_replica();
    let (author, template) = replica
        .deliver(|connection| {
            let author = Tenant::insert(connection);
            let template = insert_template(connection, &author, "shared model declaration")?;
            Ok((author, template))
        })
        .expect("another organization");
    replica.act_as(Some(author.user()));
    assert_message(
        replica
            .write(|connection| {
                insert_declaration(
                    connection,
                    &author,
                    template,
                    TableKind::ProcedureTemplateVariables,
                    "asset_model",
                    ValueStorage::AssetModel,
                    Some((&owner, model)),
                )
            })
            .expect_err("unreadable model"),
        "new row violates row-level security policy",
    );
    replica
        .deliver(|connection| grant_reader(connection, &owner, model, author.user()))
        .expect("share model");
    replica
        .write(|connection| {
            let declaration = insert_declaration(
                connection,
                &author,
                template,
                TableKind::ProcedureTemplateVariables,
                "asset_model",
                ValueStorage::AssetModel,
                Some((&owner, model)),
            )?;
            insert_variable_row(connection, &author, template, declaration, "model")
        })
        .expect("readable model from another organization");
}

/// Rows T378, T415 and T419.
#[test]
fn declarations_are_read_with_templates_and_models() {
    let (mut replica, tenant, model) = lookup_replica();
    let (reader, parent, child, descendant, run, property) = replica
        .deliver(|connection| {
            let reader = Tenant::insert(connection);
            let parent = insert_template(connection, &tenant, "readable parent")?;
            let child = insert_template(connection, &tenant, "called child")?;
            insert_variable(
                connection,
                &tenant,
                parent,
                "parent flag",
                "boolean",
                ValueStorage::Boolean,
            )?;
            insert_variable(
                connection,
                &tenant,
                child,
                "child flag",
                "boolean",
                ValueStorage::Boolean,
            )?;
            update(procedure_templates::table.find((tenant.namespace(), child)))
                .set(procedure_templates::state_id.eq("published"))
                .execute(connection)?;
            let organization = tenant.organization();
            let step = Uuid::new_v4();
            insert_into(procedure_template_steps::table)
                .values((
                    procedure_template_steps::namespace_id.eq(tenant.namespace()),
                    procedure_template_steps::id.eq(step),
                    procedure_template_steps::organization_namespace_id
                        .eq(organization.namespace_id),
                    procedure_template_steps::organization_id.eq(organization.id),
                    procedure_template_steps::parent_template_namespace_id.eq(tenant.namespace()),
                    procedure_template_steps::parent_template_id.eq(parent),
                    procedure_template_steps::name.eq("call"),
                    procedure_template_steps::position.eq(0),
                ))
                .execute(connection)?;
            insert_into(procedure_template_step_alternatives::table)
                .values((
                    procedure_template_step_alternatives::step_namespace_id.eq(tenant.namespace()),
                    procedure_template_step_alternatives::step_id.eq(step),
                    procedure_template_step_alternatives::organization_namespace_id
                        .eq(organization.namespace_id),
                    procedure_template_step_alternatives::organization_id.eq(organization.id),
                    procedure_template_step_alternatives::parent_template_namespace_id
                        .eq(tenant.namespace()),
                    procedure_template_step_alternatives::parent_template_id.eq(parent),
                    procedure_template_step_alternatives::child_template_namespace_id
                        .eq(tenant.namespace()),
                    procedure_template_step_alternatives::child_template_id.eq(child),
                    procedure_template_step_alternatives::child_template_organization_namespace_id
                        .eq(organization.namespace_id),
                    procedure_template_step_alternatives::child_template_organization_id
                        .eq(organization.id),
                    procedure_template_step_alternatives::position.eq(0),
                ))
                .execute(connection)?;
            let property =
                insert_property(connection, &tenant, model, "boolean", ValueStorage::Boolean)?;
            let descendant = Uuid::new_v4();
            insert_resource(connection, &tenant, descendant)?;
            insert_into(asset_models::table)
                .values((
                    asset_models::namespace_id.eq(tenant.namespace()),
                    asset_models::id.eq(descendant),
                    asset_models::organization_namespace_id.eq(organization.namespace_id),
                    asset_models::organization_id.eq(organization.id),
                    asset_models::project_namespace_id.eq(tenant.project().namespace_id),
                    asset_models::project_id.eq(tenant.project().id),
                    asset_models::table_name_id.eq(TableKind::AssetModels),
                    asset_models::name.eq("readable descendant"),
                    asset_models::parent_model_namespace_id.eq(tenant.namespace()),
                    asset_models::parent_model_id.eq(model),
                    asset_models::parent_model_organization_namespace_id
                        .eq(organization.namespace_id),
                    asset_models::parent_model_organization_id.eq(organization.id),
                ))
                .execute(connection)?;
            insert_ancestor(connection, &tenant, model, model, None)?;
            insert_ancestor(connection, &tenant, descendant, descendant, None)?;
            insert_ancestor(connection, &tenant, descendant, model, Some(model))?;
            let run = Uuid::new_v4();
            insert_resource(connection, &tenant, run)?;
            insert_into(aps::procedures::table)
                .values((
                    aps::procedures::namespace_id.eq(tenant.namespace()),
                    aps::procedures::id.eq(run),
                    aps::procedures::organization_namespace_id.eq(organization.namespace_id),
                    aps::procedures::organization_id.eq(organization.id),
                    aps::procedures::project_namespace_id.eq(tenant.project().namespace_id),
                    aps::procedures::project_id.eq(tenant.project().id),
                    aps::procedures::table_name_id.eq(TableKind::Procedures),
                    aps::procedures::procedure_template_namespace_id.eq(tenant.namespace()),
                    aps::procedures::procedure_template_id.eq(child),
                    aps::procedures::root_procedure_namespace_id.eq(tenant.namespace()),
                    aps::procedures::root_procedure_id.eq(run),
                ))
                .execute(connection)?;
            grant_reader(connection, &tenant, run, reader.user())?;
            Ok((reader, parent, child, descendant, run, property))
        })
        .expect("called template, model ancestry and a shared run");
    replica.act_as(Some(reader.user()));
    assert_eq!(
        aps::procedures::table
            .find((tenant.namespace(), run))
            .count()
            .get_result::<i64>(replica.connection())
            .expect("shared run"),
        1
    );
    assert_eq!(
        value_declarations::table
            .filter(value_declarations::owner_id.eq(child))
            .count()
            .get_result::<i64>(replica.connection())
            .expect("run-only declaration visibility"),
        0
    );
    assert_eq!(
        procedure_template_variables::table
            .filter(procedure_template_variables::procedure_template_id.eq(child))
            .count()
            .get_result::<i64>(replica.connection())
            .expect("run-only variable visibility"),
        0
    );
    replica
        .deliver(|connection| {
            grant_reader(connection, &tenant, parent, reader.user())?;
            grant_reader(connection, &tenant, descendant, reader.user())
        })
        .expect("share parent template and descendant model");
    assert_eq!(
        value_declarations::table
            .filter(value_declarations::owner_id.eq_any([parent, child]))
            .count()
            .get_result::<i64>(replica.connection())
            .expect("called declarations"),
        2
    );
    assert_eq!(
        procedure_template_variables::table
            .filter(procedure_template_variables::procedure_template_id.eq_any([parent, child]))
            .count()
            .get_result::<i64>(replica.connection())
            .expect("called variables"),
        2
    );
    assert_eq!(
        value_declarations::table
            .find((tenant.namespace(), model, tenant.namespace(), property))
            .count()
            .get_result::<i64>(replica.connection())
            .expect("ancestor property declaration"),
        1
    );
    assert_eq!(
        model_property_declarations::table
            .find((tenant.namespace(), model, tenant.namespace(), property))
            .count()
            .get_result::<i64>(replica.connection())
            .expect("ancestor property"),
        1
    );
}

macro_rules! declaration_check {
    ($(#[$documentation:meta])+ $name:ident, $kind:literal, $storage:ident, $accepted:expr, [$($rejected:expr),+], $constraint:literal) => {
        $(#[$documentation])+
        #[test]
        fn $name() {
            let (mut replica, tenant, model) = lookup_replica();
            let declaration = replica
                .deliver(|connection| {
                    let declaration = insert_property(
                        connection, &tenant, model, $kind, ValueStorage::$storage,
                    )?;
                    update(value_declarations::table.find((tenant.namespace(), model, tenant.namespace(), declaration)))
                        .set($accepted)
                        .execute(connection)?;
                    Ok(declaration)
                })
                .expect("accepted declaration");
            $(
                assert_message(
                    replica.deliver(|connection| {
                        update(value_declarations::table.find((tenant.namespace(), model, tenant.namespace(), declaration)))
                            .set($rejected)
                            .execute(connection)
                    }).expect_err("refused declaration"),
                    $constraint,
                );
            )+
        }
    };
}

declaration_check!(
    /// Row T8.
    declaration_kinds_share_limits,
    "text",
    Text,
    value_declarations::maximum_length.eq(64),
    [value_declarations::minimum_float.eq(0.0)],
    "value_declarations_number_columns"
);
declaration_check!(
    /// Row T10.
    number_bounds_are_ordered,
    "number",
    Float,
    (
        value_declarations::minimum_float.eq(f64::NEG_INFINITY),
        value_declarations::maximum_float.eq(f64::INFINITY)
    ),
    [(value_declarations::minimum_float.eq(2.0), value_declarations::maximum_float.eq(1.0))],
    "value_declarations_float_bounds"
);
declaration_check!(
    /// Row T11.
    number_defaults_respect_bounds,
    "number",
    Float,
    value_declarations::default_float.eq(50.0),
    [value_declarations::default_float.eq(101.0)],
    "value_declarations_float_default"
);
declaration_check!(
    /// Row T12.
    number_defaults_are_finite,
    "number",
    Float,
    value_declarations::default_float.eq(50.0),
    [
        value_declarations::default_float.eq(f64::INFINITY),
        (
            value_declarations::minimum_float.eq(f64::NEG_INFINITY),
            value_declarations::maximum_float.eq(f64::INFINITY),
            value_declarations::default_float.eq(f64::INFINITY)
        )
    ],
    "value_declarations_float_default"
);
declaration_check!(
    /// Row T13.
    integer_bounds_are_ordered,
    "integer",
    Integer,
    (
        value_declarations::minimum_integer.eq(i64::MIN),
        value_declarations::maximum_integer.eq(i64::MAX)
    ),
    [(
        value_declarations::minimum_integer.eq(2_i64),
        value_declarations::maximum_integer.eq(1_i64)
    )],
    "value_declarations_integer_bounds"
);
declaration_check!(
    /// Row T14.
    integer_defaults_respect_bounds,
    "integer",
    Integer,
    (
        value_declarations::minimum_integer.eq(0_i64),
        value_declarations::maximum_integer.eq(10_i64),
        value_declarations::default_integer.eq(5_i64)
    ),
    [value_declarations::default_integer.eq(11_i64)],
    "value_declarations_integer_default"
);
declaration_check!(
    /// Row T15.
    boolean_defaults_use_their_kind,
    "boolean",
    Boolean,
    value_declarations::default_boolean.eq(true),
    [(
        value_declarations::value_kind_id.eq("uuid"),
        value_declarations::storage_id.eq(ValueStorage::Uuid)
    )],
    "value_declarations_boolean_columns"
);
declaration_check!(
    /// Row T16.
    text_limits_have_bounded_size,
    "text",
    Text,
    value_declarations::maximum_length.eq(65536),
    [value_declarations::maximum_length.eq(0), value_declarations::maximum_length.eq(65537)],
    "value_declarations_maximum_length"
);
declaration_check!(
    /// Rows T16 and T17.
    text_defaults_fit,
    "text",
    Text,
    (value_declarations::maximum_length.eq(1), value_declarations::default_text.eq("a")),
    [value_declarations::default_text.eq("ab")],
    "value_declarations_text_default"
);
declaration_check!(
    /// Row T19.
    instants_carry_clock_policy,
    "instant",
    Instant,
    value_declarations::clock_checked.eq(false),
    [
        value_declarations::clock_checked.eq(None::<bool>),
        (
            value_declarations::value_kind_id.eq("uuid"),
            value_declarations::storage_id.eq(ValueStorage::Uuid)
        )
    ],
    "value_declarations_instant_columns"
);
declaration_check!(
    /// Row T24.
    asset_typing_requires_one_source,
    "asset",
    Asset,
    value_declarations::requires_asset.eq(false),
    [(
        value_declarations::asset_model_namespace_id.eq(None::<Uuid>),
        value_declarations::asset_model_id.eq(None::<Uuid>),
        value_declarations::asset_model_organization_namespace_id.eq(None::<Uuid>),
        value_declarations::asset_model_organization_id.eq(None::<Uuid>)
    )],
    "value_declarations_model_columns"
);
declaration_check!(
    /// Row T27.
    asset_roles_are_present,
    "asset",
    Asset,
    value_declarations::role_id.eq("input"),
    [value_declarations::role_id.eq(None::<&str>)],
    "value_declarations_role_columns"
);
declaration_check!(
    /// Rows T27 and T29.
    collection_roles_are_present,
    "asset_collection",
    AssetCollection,
    value_declarations::role_id.eq("input"),
    [value_declarations::role_id.eq(None::<&str>)],
    "value_declarations_role_columns"
);
declaration_check!(
    /// Row T27.
    scalar_declarations_have_no_role,
    "text",
    Text,
    value_declarations::maximum_length.eq(64),
    [value_declarations::role_id.eq("input")],
    "value_declarations_role_columns"
);
declaration_check!(
    /// Row T28.
    asset_requirements_are_stated,
    "asset",
    Asset,
    value_declarations::requires_asset.eq(false),
    [value_declarations::requires_asset.eq(None::<bool>)],
    "value_declarations_role_columns"
);
declaration_check!(
    /// Row T29.
    collections_name_their_model,
    "asset_collection",
    AssetCollection,
    value_declarations::maximum_count.eq(8),
    [(
        value_declarations::asset_model_namespace_id.eq(None::<Uuid>),
        value_declarations::asset_model_id.eq(None::<Uuid>),
        value_declarations::asset_model_organization_namespace_id.eq(None::<Uuid>),
        value_declarations::asset_model_organization_id.eq(None::<Uuid>),
        value_declarations::typing_declaration_namespace_id.eq(Uuid::new_v4()),
        value_declarations::typing_declaration_id.eq(Uuid::new_v4())
    )],
    "value_declarations_model_columns"
);
declaration_check!(
    /// Row T28.
    asset_requirement_is_kind_specific,
    "text",
    Text,
    value_declarations::maximum_length.eq(1),
    [value_declarations::requires_asset.eq(false)],
    "value_declarations_role_columns"
);
declaration_check!(
    /// Row T30.
    collection_counts_are_ordered,
    "asset_collection",
    AssetCollection,
    (value_declarations::minimum_count.eq(0), value_declarations::maximum_count.eq(8)),
    [value_declarations::minimum_count.eq(-1), value_declarations::maximum_count.eq(-1)],
    "value_declarations_counts"
);
declaration_check!(
    /// Row T34.
    formula_declarations_have_no_default,
    "molecular_formula",
    Text,
    value_declarations::default_text.eq(None::<&str>),
    [value_declarations::default_text.eq("H2O")],
    "value_declarations_text_columns"
);
declaration_check!(
    /// Row T34.
    point_declarations_have_no_default,
    "point",
    Point,
    value_declarations::default_text.eq(None::<&str>),
    [value_declarations::default_text.eq("POINT(0 0)")],
    "value_declarations_text_columns"
);
declaration_check!(
    /// Row T34.
    identifier_declarations_have_no_default,
    "uuid",
    Uuid,
    value_declarations::default_text.eq(None::<&str>),
    [value_declarations::default_text.eq("bc3cf2e2-768c-4af9-bf86-65f23378a212")],
    "value_declarations_text_columns"
);
declaration_check!(
    /// Row T34.
    asset_declarations_have_no_default,
    "asset",
    Asset,
    value_declarations::default_text.eq(None::<&str>),
    [value_declarations::default_text.eq("tube 1")],
    "value_declarations_text_columns"
);
declaration_check!(
    /// Row T405.
    json_declarations_have_text_limits_without_defaults,
    "json",
    Text,
    value_declarations::maximum_length.eq(4096),
    [value_declarations::maximum_length.eq(None::<i32>), value_declarations::default_text.eq("{}")],
    "value_declarations_text_columns"
);
declaration_check!(
    /// Row T406.
    number_units_are_ucum,
    "number",
    Float,
    value_declarations::unit.eq("uL"),
    [value_declarations::unit.eq("not_a_unit")],
    "value_declarations_unit_ucum"
);
declaration_check!(
    /// Row T409.
    integers_have_no_unit,
    "integer",
    Integer,
    value_declarations::unit.eq(None::<&str>),
    [value_declarations::unit.eq("m")],
    "value_declarations_number_columns"
);
declaration_check!(
    /// Row T409.
    texts_have_no_unit,
    "text",
    Text,
    value_declarations::unit.eq(None::<&str>),
    [value_declarations::unit.eq("m")],
    "value_declarations_number_columns"
);
declaration_check!(
    /// Row T412.
    strict_numbers_need_a_finite_bound,
    "number",
    Float,
    value_declarations::range_enforcement_id.eq("strict"),
    [(
        value_declarations::minimum_float.eq(f64::NEG_INFINITY),
        value_declarations::maximum_float.eq(f64::INFINITY)
    )],
    "value_declarations_strict_bound"
);
declaration_check!(
    /// Row T413.
    tolerances_belong_to_numbers,
    "number",
    Float,
    value_declarations::tolerance_percentage.eq(5.0),
    [(
        value_declarations::value_kind_id.eq("uuid"),
        value_declarations::storage_id.eq(ValueStorage::Uuid),
        value_declarations::minimum_float.eq(None::<f64>),
        value_declarations::maximum_float.eq(None::<f64>)
    )],
    "value_declarations_number_columns"
);
declaration_check!(
    /// Row T414.
    tolerances_are_positive,
    "number",
    Float,
    value_declarations::tolerance_percentage.eq(5.0),
    [
        value_declarations::tolerance_percentage.eq(0.0),
        value_declarations::tolerance_percentage.eq(-1.0)
    ],
    "value_declarations_tolerance_positive"
);
declaration_check!(
    /// Row T608.
    numbers_have_both_bounds,
    "number",
    Float,
    (
        value_declarations::minimum_float.eq(-80.0),
        value_declarations::maximum_float.eq(f64::INFINITY)
    ),
    [
        value_declarations::minimum_float.eq(None::<f64>),
        value_declarations::maximum_float.eq(None::<f64>)
    ],
    "value_declarations_number_columns"
);
declaration_check!(
    /// Row T608.
    integers_have_both_bounds,
    "integer",
    Integer,
    (
        value_declarations::minimum_integer.eq(i64::MIN),
        value_declarations::maximum_integer.eq(i64::MAX)
    ),
    [
        value_declarations::minimum_integer.eq(None::<i64>),
        value_declarations::maximum_integer.eq(None::<i64>)
    ],
    "value_declarations_integer_columns"
);
declaration_check!(
    /// Row T641.
    number_units_use_strict_spelling,
    "number",
    Float,
    value_declarations::unit.eq("m2"),
    [
        value_declarations::unit.eq("m+2"),
        value_declarations::unit.eq("m02"),
        value_declarations::unit.eq("m1"),
        value_declarations::unit.eq("(m)")
    ],
    "value_declarations_unit_ucum"
);

/// Row T608.
#[test]
fn numbers_hold_their_open_bounds() {
    let (mut replica, tenant, model) = lookup_replica();
    let (temperature, count) = replica
        .deliver(|connection| {
            let temperature =
                insert_property(connection, &tenant, model, "number", ValueStorage::Float)?;
            update(value_declarations::table.find((
                tenant.namespace(),
                model,
                tenant.namespace(),
                temperature,
            )))
            .set((
                value_declarations::minimum_float.eq(-80.0),
                value_declarations::maximum_float.eq(f64::INFINITY),
            ))
            .execute(connection)?;
            let count =
                insert_property(connection, &tenant, model, "integer", ValueStorage::Integer)?;
            Ok((temperature, count))
        })
        .expect("a number without a maximum and an integer without bounds");
    let mut held = |declaration| {
        value_declarations::table
            .find((tenant.namespace(), model, tenant.namespace(), declaration))
            .select((
                value_declarations::minimum_float,
                value_declarations::maximum_float,
                value_declarations::minimum_integer,
                value_declarations::maximum_integer,
            ))
            .first::<(Option<f64>, Option<f64>, Option<i64>, Option<i64>)>(replica.connection())
            .expect("held bounds")
    };
    assert_eq!(held(temperature), (Some(-80.0), Some(f64::INFINITY), None, None));
    assert_eq!(held(count), (None, None, Some(i64::MIN), Some(i64::MAX)));
}

/// Row T607.
#[test]
fn unit_rules_are_declared_lookup_rows() {
    let mut replica = Replica::new();
    assert_eq!(
        unit_rules::table
            .order(unit_rules::id)
            .select(unit_rules::id)
            .load::<String>(replica.connection())
            .expect("unit rules"),
        ["any", "parameter", "product", "unit"]
    );
}

/// A number parameter of a catalog function, or a boolean one without unit
/// rule and ratio scale.
struct Parameter<'a> {
    position: i32,
    unit: Option<&'a str>,
    unit_rule: Option<&'a str>,
    unit_position: Option<i32>,
    ratio_scale: Option<bool>,
}

impl Parameter<'_> {
    /// A number in any unit at `position`.
    fn number(position: i32) -> Self {
        Self {
            position,
            unit: None,
            unit_rule: Some("any"),
            unit_position: None,
            ratio_scale: Some(false),
        }
    }
}

/// Inserts the catalog function `name` with `parameters`, whose result has the
/// kind, unit rule and unit position of `result`.
fn insert_function(
    connection: &mut SqliteConnection,
    name: &str,
    usage: &str,
    (kind, unit_rule, unit_position): (&str, Option<&str>, Option<i32>),
    parameters: &[Parameter<'_>],
) -> QueryResult<()> {
    let (namespace, owner) = (Uuid::new_v4(), Uuid::new_v4());
    insert_into(catalog_functions::table)
        .values((
            catalog_functions::id.eq(name),
            catalog_functions::owner_namespace_id.eq(namespace),
            catalog_functions::owner_id.eq(owner),
            catalog_functions::result_kind_id.eq(kind),
            catalog_functions::result_unit_rule_id.eq(unit_rule),
            catalog_functions::result_unit_position.eq(unit_position),
            catalog_functions::use_id.eq(usage),
            catalog_functions::label.eq(name),
            catalog_functions::description.eq(name),
        ))
        .execute(connection)?;
    for parameter in parameters {
        let identifier = Uuid::new_v4();
        let number = parameter.unit_rule.is_some();
        let kind = if number { "number" } else { "boolean" };
        let storage = if number { ValueStorage::Float } else { ValueStorage::Boolean };
        insert_into(value_declarations::table)
            .values((
                value_declarations::owner_namespace_id.eq(namespace),
                value_declarations::owner_id.eq(owner),
                value_declarations::namespace_id.eq(namespace),
                value_declarations::id.eq(identifier),
                value_declarations::table_name_id.eq(TableKind::CatalogFunctionParameters),
                value_declarations::value_kind_id.eq(kind),
                value_declarations::storage_id.eq(storage),
                value_declarations::minimum_float.eq(number.then_some(f64::NEG_INFINITY)),
                value_declarations::maximum_float.eq(number.then_some(f64::INFINITY)),
                value_declarations::unit.eq(parameter.unit),
            ))
            .execute(connection)?;
        insert_into(catalog_function_parameters::table)
            .values((
                catalog_function_parameters::owner_namespace_id.eq(namespace),
                catalog_function_parameters::owner_id.eq(owner),
                catalog_function_parameters::namespace_id.eq(namespace),
                catalog_function_parameters::id.eq(identifier),
                catalog_function_parameters::catalog_function_id.eq(name),
                catalog_function_parameters::position.eq(parameter.position),
                catalog_function_parameters::name.eq(format!("parameter {}", parameter.position)),
                catalog_function_parameters::label.eq("Parameter"),
                catalog_function_parameters::description.eq("An argument."),
                catalog_function_parameters::value_kind_id.eq(kind),
                catalog_function_parameters::unit_text.eq(parameter.unit.unwrap_or_default()),
                catalog_function_parameters::unit_rule_id.eq(parameter.unit_rule),
                catalog_function_parameters::unit_position.eq(parameter.unit_position),
                catalog_function_parameters::ratio_scale.eq(parameter.ratio_scale),
            ))
            .execute(connection)?;
    }
    Ok(())
}

/// Rows T614, T615, T616 and T639.
#[test]
fn functions_state_units_for_numbers_alone() {
    let mut replica = Replica::new();
    replica
        .deliver(|connection| {
            insert_function(
                connection,
                "scale",
                "derived",
                ("number", Some("parameter"), Some(1)),
                &[
                    Parameter { ratio_scale: Some(true), ..Parameter::number(1) },
                    Parameter { unit: Some("1"), unit_rule: Some("unit"), ..Parameter::number(2) },
                    Parameter {
                        unit_rule: Some("parameter"),
                        unit_position: Some(1),
                        ..Parameter::number(3)
                    },
                    Parameter { unit_rule: None, ratio_scale: None, ..Parameter::number(4) },
                ],
            )
        })
        .expect("function of numbers and a flag");
    for (position, change, constraint) in [
        (4, "unit_rule_id = 'any'", "catalog_function_parameters_unit_rule"),
        (1, "unit_rule_id = NULL", "catalog_function_parameters_unit_rule"),
        (1, "unit_rule_id = 'product'", "catalog_function_parameters_unit_rule"),
        (1, "unit_rule_id = 'unit'", "catalog_function_parameters_unit_rule"),
        (2, "unit_rule_id = 'any'", "catalog_function_parameters_unit_rule"),
        (1, "unit_position = 2", "catalog_function_parameters_unit_position"),
        (3, "unit_position = NULL", "catalog_function_parameters_unit_position"),
        (3, "unit_position = 3", "catalog_function_parameters_unit_position"),
        (4, "ratio_scale = FALSE", "catalog_function_parameters_ratio_scale"),
        (1, "ratio_scale = NULL", "catalog_function_parameters_ratio_scale"),
    ] {
        assert_message(
            replica
                .deliver(|connection| {
                    sql_query(format!(
                        "UPDATE catalog_function_parameters SET {change} WHERE catalog_function_id = 'scale' AND position = {position}"
                    ))
                    .execute(connection)
                })
                .expect_err(change),
            constraint,
        );
    }
    for change in [
        "result_kind_id = 'boolean'",
        "result_unit_rule_id = NULL, result_unit_position = NULL",
        "result_unit_rule_id = 'unit', result_unit_position = NULL",
        "result_unit_rule_id = 'product'",
        "result_unit_position = NULL",
    ] {
        assert_message(
            replica
                .deliver(|connection| {
                    sql_query(format!("UPDATE catalog_functions SET {change} WHERE id = 'scale'"))
                        .execute(connection)
                })
                .expect_err(change),
            "catalog_functions_result_unit_rule",
        );
    }
    replica
        .deliver(|connection| {
            update(catalog_functions::table.find("scale"))
                .set((
                    catalog_functions::result_unit_rule_id.eq("product"),
                    catalog_functions::result_unit_position.eq(None::<i32>),
                ))
                .execute(connection)
        })
        .expect("result in the product of the units");
}

/// Row T324.
#[test]
fn clients_read_the_function_catalog_and_never_write_it() {
    let (mut replica, _, _) = lookup_replica();
    let insert = |connection: &mut SqliteConnection| {
        insert_function(connection, "added", "constraint", ("boolean", None, None), &[])
    };
    assert_message(
        replica.write(insert).expect_err("function written by a client"),
        "not authorized",
    );
    replica.deliver(insert).expect("function added by a migration");
    assert_eq!(
        catalog_functions::table
            .filter(catalog_functions::id.eq("added"))
            .count()
            .get_result::<i64>(replica.connection())
            .expect("catalog functions"),
        1
    );
}

/// Row T474.
#[test]
fn the_replica_agrees_with_the_server_on_units() {
    let mut replica = Replica::new();
    for (expression, expected) in [
        ("ucum_is_strict('mg')", true),
        ("ucum_is_strict('no-such-unit')", false),
        ("ucum_is_commensurable('mg', 'kg')", true),
        ("ucum_is_commensurable('mg', 'mL')", false),
        ("ucum_is_same_unit('km', '1000.m')", true),
        ("ucum_is_same_unit('mg', 'g')", false),
        ("ucum_is_ratio_scale('mg')", true),
        ("ucum_is_ratio_scale('Cel')", false),
        ("ucum_coherent_unit('Cel') = 'K'", true),
        ("ucum_coherent_unit('mL') = 'm3'", true),
        ("ucum_convert(25, 'Cel', 'K') = 298.15", true),
        ("ucum_convert(5, 'mg', 'kg') = 0.000005", true),
    ] {
        assert_eq!(
            diesel::select(diesel::dsl::sql::<diesel::sql_types::Bool>(expression))
                .get_result::<bool>(replica.connection())
                .expect(expression),
            expected,
            "{expression}"
        );
    }
}

fn set_direction(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    template: Uuid,
    variable: Uuid,
    direction: &str,
) -> QueryResult<usize> {
    update(procedure_template_variables::table.find((
        tenant.namespace(),
        template,
        tenant.namespace(),
        variable,
    )))
    .set(procedure_template_variables::direction_id.eq(direction))
    .execute(connection)
}

fn insert_model(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    name: &str,
    parent: Option<Uuid>,
) -> QueryResult<Uuid> {
    let model = Uuid::new_v4();
    let organization = tenant.organization();
    let project = tenant.project();
    insert_resource(connection, tenant, model)?;
    insert_into(asset_models::table)
        .values((
            asset_models::namespace_id.eq(tenant.namespace()),
            asset_models::id.eq(model),
            asset_models::organization_namespace_id.eq(organization.namespace_id),
            asset_models::organization_id.eq(organization.id),
            asset_models::project_namespace_id.eq(project.namespace_id),
            asset_models::project_id.eq(project.id),
            asset_models::table_name_id.eq(TableKind::AssetModels),
            asset_models::name.eq(name),
            asset_models::parent_model_namespace_id.eq(parent.map(|_| tenant.namespace())),
            asset_models::parent_model_id.eq(parent),
            asset_models::parent_model_organization_namespace_id
                .eq(parent.map(|_| organization.namespace_id)),
            asset_models::parent_model_organization_id.eq(parent.map(|_| organization.id)),
        ))
        .execute(connection)?;
    Ok(model)
}

/// Inserts the drawing `name` in the project of `tenant`.
fn insert_drawing(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    name: &str,
) -> QueryResult<Uuid> {
    let drawing = Uuid::new_v4();
    let organization = tenant.organization();
    let project = tenant.project();
    insert_resource(connection, tenant, drawing)?;
    insert_into(drawings::table)
        .values((
            drawings::namespace_id.eq(tenant.namespace()),
            drawings::id.eq(drawing),
            drawings::organization_namespace_id.eq(organization.namespace_id),
            drawings::organization_id.eq(organization.id),
            drawings::project_namespace_id.eq(project.namespace_id),
            drawings::project_id.eq(project.id),
            drawings::table_name_id.eq(TableKind::Drawings),
            drawings::name.eq(name),
            drawings::svg.eq("<svg/>"),
        ))
        .execute(connection)?;
    Ok(drawing)
}

/// Shows `model` by `drawing` in `view`.
fn show_model(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    model: Uuid,
    view: &str,
    drawing: Uuid,
) -> QueryResult<usize> {
    let organization = tenant.organization();
    insert_into(asset_model_drawings::table)
        .values((
            asset_model_drawings::asset_model_namespace_id.eq(tenant.namespace()),
            asset_model_drawings::asset_model_id.eq(model),
            asset_model_drawings::view_id.eq(view),
            asset_model_drawings::organization_namespace_id.eq(organization.namespace_id),
            asset_model_drawings::organization_id.eq(organization.id),
            asset_model_drawings::drawing_namespace_id.eq(tenant.namespace()),
            asset_model_drawings::drawing_id.eq(drawing),
        ))
        .execute(connection)
}

/// A drawing of a model in one view, as `asset_model_views` lists it.
#[derive(Debug, PartialEq, Eq, diesel::QueryableByName)]
struct ModelView {
    #[diesel(sql_type = diesel::sql_types::Text)]
    view_id: String,
    #[diesel(sql_type = UuidSql)]
    drawing_id: Uuid,
    #[diesel(sql_type = diesel::sql_types::Nullable<diesel::sql_types::Text>)]
    drawing_part: Option<String>,
}

fn model_views(connection: &mut SqliteConnection, model: Uuid) -> Vec<ModelView> {
    sql_query(
        "SELECT view_id, drawing_id, drawing_part FROM asset_model_views WHERE asset_model_id = ? ORDER BY view_id",
    )
    .bind::<UuidSql, _>(model)
    .load(connection)
    .expect("views of a model")
}

#[test]
fn a_device_shows_a_model_by_the_views_of_its_nearest_drawn_ancestor() {
    let mut replica = Replica::new();
    let tenant = replica.deliver(|connection| Ok(Tenant::insert(connection))).expect("tenant");
    replica.act_as(Some(tenant.user()));
    let (sample, leaf, front, above) = replica
        .write(|connection| {
            let sample = insert_model(connection, &tenant, "plant part", None)?;
            let leaf = insert_model(connection, &tenant, "leaf", Some(sample))?;
            update(asset_models::table.filter(asset_models::id.eq(leaf)))
                .set(asset_models::drawing_part.eq("leaf"))
                .execute(connection)?;
            let front = insert_drawing(connection, &tenant, "plant")?;
            let above = insert_drawing(connection, &tenant, "plant from above")?;
            show_model(connection, &tenant, sample, "above", above)?;
            show_model(connection, &tenant, sample, "front", front)?;
            Ok((sample, leaf, front, above))
        })
        .expect("drawn model line");
    let view = |view: &str, drawing: Uuid, part: Option<&str>| {
        ModelView {
            view_id: view.to_owned(),
            drawing_id: drawing,
            drawing_part: part.map(str::to_owned),
        }
    };
    assert_eq!(
        model_views(replica.connection(), sample),
        [view("above", above, None), view("front", front, None)]
    );
    assert_eq!(
        model_views(replica.connection(), leaf),
        [view("above", above, Some("leaf")), view("front", front, Some("leaf"))]
    );
    replica
        .write(|connection| show_model(connection, &tenant, leaf, "front", above))
        .expect("drawing of the leaf");
    assert_eq!(model_views(replica.connection(), leaf), [view("front", above, Some("leaf"))]);
}

/// A variable reading or writing a property through an asset variable, each
/// with the kind and unit the row copies.
#[derive(Clone, Copy)]
struct PropertyVariable<'a> {
    variable: (Uuid, &'a str, &'a str),
    asset: (Uuid, &'a str),
    property: (Uuid, Uuid),
    writes: bool,
}

fn insert_property_variable(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    template: Uuid,
    row: PropertyVariable<'_>,
) -> QueryResult<usize> {
    let organization = tenant.organization();
    insert_into(procedure_template_property_variables::table)
        .values((
            procedure_template_property_variables::variable_namespace_id.eq(tenant.namespace()),
            procedure_template_property_variables::variable_id.eq(row.variable.0),
            procedure_template_property_variables::resource_namespace_id.eq(tenant.namespace()),
            procedure_template_property_variables::resource_id.eq(template),
            procedure_template_property_variables::organization_namespace_id
                .eq(organization.namespace_id),
            procedure_template_property_variables::organization_id.eq(organization.id),
            procedure_template_property_variables::value_kind_id.eq(row.variable.1),
            procedure_template_property_variables::unit_text.eq(row.variable.2),
            procedure_template_property_variables::asset_variable_namespace_id
                .eq(tenant.namespace()),
            procedure_template_property_variables::asset_variable_id.eq(row.asset.0),
            procedure_template_property_variables::asset_variable_kind_id.eq(row.asset.1),
            procedure_template_property_variables::property_model_namespace_id
                .eq(tenant.namespace()),
            procedure_template_property_variables::property_model_id.eq(row.property.0),
            procedure_template_property_variables::property_namespace_id.eq(tenant.namespace()),
            procedure_template_property_variables::property_id.eq(row.property.1),
            procedure_template_property_variables::writes.eq(row.writes),
        ))
        .execute(connection)
}

/// Rows T507, T510 and T511.
#[test]
fn property_variables_read_into_locals_and_write_assets() {
    let (mut replica, tenant, model) = lookup_replica();
    let insert_number = |connection: &mut SqliteConnection, template, name: &str, direction| {
        let variable =
            insert_variable(connection, &tenant, template, name, "number", ValueStorage::Float)?;
        set_direction(connection, &tenant, template, variable, direction)?;
        QueryResult::Ok(variable)
    };
    let (template, [local, input, output, spare], [sample, typing, typed]) = replica
        .deliver(|connection| {
            let template = insert_template(connection, &tenant, "reads properties")?;
            let numbers = [
                insert_number(connection, template, "local", "local")?,
                insert_number(connection, template, "input", "input")?,
                insert_number(connection, template, "output", "output")?,
                insert_number(connection, template, "spare", "local")?,
            ];
            let descendant = insert_model(connection, &tenant, "descendant", Some(model))?;
            let sample =
                insert_asset_variable(connection, &tenant, template, descendant, "sample", false)?;
            let typing = insert_declaration(
                connection,
                &tenant,
                template,
                TableKind::ProcedureTemplateVariables,
                "asset_model",
                ValueStorage::AssetModel,
                Some((&tenant, descendant)),
            )?;
            insert_variable_row(connection, &tenant, template, typing, "model")?;
            let typed =
                insert_asset_variable(connection, &tenant, template, descendant, "typed", false)?;
            update(value_declarations::table.find((
                tenant.namespace(),
                template,
                tenant.namespace(),
                typed,
            )))
            .set((
                value_declarations::asset_model_namespace_id.eq(None::<Uuid>),
                value_declarations::asset_model_id.eq(None::<Uuid>),
                value_declarations::asset_model_organization_namespace_id.eq(None::<Uuid>),
                value_declarations::asset_model_organization_id.eq(None::<Uuid>),
                value_declarations::typing_declaration_namespace_id.eq(tenant.namespace()),
                value_declarations::typing_declaration_id.eq(typing),
            ))
            .execute(connection)?;
            Ok((template, numbers, [sample, typing, typed]))
        })
        .expect("template reading properties");
    let (of_model, of_assets, descendant) = replica
        .deliver(|connection| {
            let descendant = asset_models::table
                .filter(asset_models::name.eq("descendant"))
                .select(asset_models::id)
                .first::<Uuid>(connection)?;
            let of_model =
                insert_property(connection, &tenant, model, "number", ValueStorage::Float)?;
            let of_assets = insert_declaration(
                connection,
                &tenant,
                descendant,
                TableKind::ModelPropertyDeclarations,
                "number",
                ValueStorage::Float,
                None,
            )?;
            insert_into(model_property_declarations::table)
                .values((
                    model_property_declarations::namespace_id.eq(tenant.namespace()),
                    model_property_declarations::id.eq(of_assets),
                    model_property_declarations::model_namespace_id.eq(tenant.namespace()),
                    model_property_declarations::model_id.eq(descendant),
                    model_property_declarations::name.eq("of assets"),
                    model_property_declarations::applies_to_assets.eq(true),
                    model_property_declarations::organization_namespace_id
                        .eq(tenant.organization().namespace_id),
                    model_property_declarations::organization_id.eq(tenant.organization().id),
                ))
                .execute(connection)?;
            Ok((of_model, of_assets, descendant))
        })
        .expect("properties along the model line");
    let row = PropertyVariable {
        variable: (local, "number", ""),
        asset: (sample, "asset"),
        property: (model, of_model),
        writes: false,
    };
    for (refused, expected) in [
        (
            PropertyVariable { asset: (spare, "number"), ..row },
            "procedure_template_property_variables_asset_variable_kind",
        ),
        (
            PropertyVariable { variable: (input, "number", ""), ..row },
            "property variable is no local",
        ),
        (
            PropertyVariable { variable: (output, "number", ""), ..row },
            "property variable is no local",
        ),
        (
            PropertyVariable { variable: (output, "number", ""), writes: true, ..row },
            "property variable writes a property of the model",
        ),
        (
            PropertyVariable {
                variable: (output, "number", ""),
                asset: (typing, "asset_model"),
                property: (descendant, of_assets),
                writes: true,
            },
            "property variable writes a property of the model",
        ),
    ] {
        assert_message(
            replica
                .write(|connection| {
                    insert_property_variable(connection, &tenant, template, refused)
                })
                .expect_err(expected),
            expected,
        );
    }
    replica
        .write(|connection| {
            insert_property_variable(connection, &tenant, template, row)?;
            insert_property_variable(
                connection,
                &tenant,
                template,
                PropertyVariable {
                    variable: (spare, "number", ""),
                    asset: (typing, "asset_model"),
                    ..row
                },
            )?;
            insert_property_variable(
                connection,
                &tenant,
                template,
                PropertyVariable {
                    variable: (output, "number", ""),
                    asset: (typed, "asset"),
                    property: (descendant, of_assets),
                    writes: true,
                },
            )
        })
        .expect("two locals reading a property and an output writing one of its assets");
}

/// Computes `variable` with `function` as the instruction for `instructs`.
fn insert_derived_variable(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    template: Uuid,
    variable: Uuid,
    (function, result_kind): (&str, &str),
    instructs: Uuid,
) -> QueryResult<usize> {
    let organization = tenant.organization();
    insert_into(procedure_template_derived_variables::table)
        .values((
            procedure_template_derived_variables::variable_namespace_id.eq(tenant.namespace()),
            procedure_template_derived_variables::variable_id.eq(variable),
            procedure_template_derived_variables::resource_namespace_id.eq(tenant.namespace()),
            procedure_template_derived_variables::resource_id.eq(template),
            procedure_template_derived_variables::organization_namespace_id
                .eq(organization.namespace_id),
            procedure_template_derived_variables::organization_id.eq(organization.id),
            procedure_template_derived_variables::catalog_function_id.eq(function),
            procedure_template_derived_variables::result_kind_id.eq(result_kind),
            procedure_template_derived_variables::instructs_variable_namespace_id
                .eq(tenant.namespace()),
            procedure_template_derived_variables::instructs_variable_id.eq(instructs),
        ))
        .execute(connection)
}

/// Row T617.
#[test]
fn an_input_has_one_instruction() {
    let (mut replica, tenant, _) = lookup_replica();
    let (template, [first, second, target]) = replica
        .deliver(|connection| {
            insert_function(
                connection,
                "example_derived",
                "derived",
                ("number", Some("any"), None),
                &[],
            )?;
            let template = insert_template(connection, &tenant, "instructed")?;
            let mut numbers = [Uuid::new_v4(); 3];
            for (number, (name, direction)) in numbers.iter_mut().zip([
                ("first", "local"),
                ("second", "local"),
                ("target", "input"),
            ]) {
                *number = insert_number_variable(
                    connection, &tenant, template, name, direction, MILLIGRAMS,
                )?;
            }
            Ok((template, numbers))
        })
        .expect("template with an instruction");
    let mut instruct = |variable| {
        replica.write(|connection| {
            insert_derived_variable(
                connection,
                &tenant,
                template,
                variable,
                ("example_derived", "number"),
                target,
            )
        })
    };
    instruct(first).expect("instruction for an input");
    assert_message(
        instruct(second).expect_err("second instruction for one input"),
        "procedure_template_derived_variables_rls.instructs_variable_id",
    );
}

/// The template `weigh` with the asset `animal`, the output `weight` and the
/// local `scratch`, and the template `surgery` requiring runs of it.
struct Origin {
    required: Uuid,
    animal: Uuid,
    weight: Uuid,
    scratch: Uuid,
    requiring: Uuid,
    patient: Uuid,
    load: Uuid,
    corrected: Uuid,
    last: Uuid,
    animals: Uuid,
}

fn insert_origin(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    model: Uuid,
) -> QueryResult<Origin> {
    let required = insert_template(connection, tenant, "weigh")?;
    let requiring = insert_template(connection, tenant, "surgery")?;
    let mut number = |template, name, direction| {
        insert_number_variable(connection, tenant, template, name, direction, MILLIGRAMS)
    };
    let weight = number(required, "weight", "output")?;
    let scratch = number(required, "scratch", "local")?;
    let load = number(requiring, "load", "input")?;
    let corrected = number(requiring, "corrected", "local")?;
    let last = number(requiring, "last", "output")?;
    let mut asset = |template, name, collection| {
        insert_asset_variable(connection, tenant, template, model, name, collection)
    };
    Ok(Origin {
        required,
        animal: asset(required, "animal", false)?,
        weight,
        scratch,
        requiring,
        patient: asset(requiring, "patient", false)?,
        load,
        corrected,
        last,
        animals: asset(requiring, "animals", true)?,
    })
}

/// A requirement of `template` on the origin of an input, whose kind the row
/// copies.
#[derive(Clone, Copy)]
struct Requirement<'a> {
    template: Uuid,
    input: (Uuid, &'a str),
    owner: &'a Tenant,
    required: (Uuid, Uuid),
    presence: &'a str,
    through_sources: bool,
    maximum_age: Option<i32>,
    hidden: Option<Uuid>,
}

fn insert_requirement(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    row: Requirement<'_>,
) -> QueryResult<Uuid> {
    let requirement = Uuid::new_v4();
    let organization = tenant.organization();
    insert_into(procedure_template_origin_requirements::table)
        .values((
            procedure_template_origin_requirements::namespace_id.eq(tenant.namespace()),
            procedure_template_origin_requirements::id.eq(requirement),
            procedure_template_origin_requirements::organization_namespace_id
                .eq(organization.namespace_id),
            procedure_template_origin_requirements::organization_id.eq(organization.id),
            procedure_template_origin_requirements::procedure_template_namespace_id
                .eq(tenant.namespace()),
            procedure_template_origin_requirements::procedure_template_id.eq(row.template),
            procedure_template_origin_requirements::input_variable_namespace_id
                .eq(tenant.namespace()),
            procedure_template_origin_requirements::input_variable_id.eq(row.input.0),
            procedure_template_origin_requirements::input_value_kind_id.eq(row.input.1),
            procedure_template_origin_requirements::required_template_namespace_id
                .eq(row.owner.namespace()),
            procedure_template_origin_requirements::required_template_id.eq(row.required.0),
            procedure_template_origin_requirements::required_template_organization_namespace_id
                .eq(row.owner.organization().namespace_id),
            procedure_template_origin_requirements::required_template_organization_id
                .eq(row.owner.organization().id),
            procedure_template_origin_requirements::required_variable_namespace_id
                .eq(row.owner.namespace()),
            procedure_template_origin_requirements::required_variable_id.eq(row.required.1),
            procedure_template_origin_requirements::presence_id.eq(row.presence),
            procedure_template_origin_requirements::through_sources.eq(row.through_sources),
            procedure_template_origin_requirements::maximum_age.eq(row.maximum_age),
            procedure_template_origin_requirements::range_enforcement_id.eq("strict"),
            procedure_template_origin_requirements::hidden_variable_namespace_id
                .eq(row.hidden.map(|_| row.owner.namespace())),
            procedure_template_origin_requirements::hidden_variable_id.eq(row.hidden),
        ))
        .execute(connection)?;
    Ok(requirement)
}

/// The requirement of `origin` that its load is a weight of a `weigh` run.
fn weight_requirement<'a>(tenant: &'a Tenant, origin: &Origin) -> Requirement<'a> {
    Requirement {
        template: origin.requiring,
        input: (origin.load, "number"),
        owner: tenant,
        required: (origin.required, origin.weight),
        presence: "required",
        through_sources: false,
        maximum_age: None,
        hidden: None,
    }
}

/// Rows T90, T336, T337, T338, T339, T340, T341, T342, T343, T496 and T498.
#[test]
fn origin_requirements_fit_the_variables_they_name() {
    let (mut replica, tenant, model) = lookup_replica();
    let origin =
        replica.deliver(|connection| insert_origin(connection, &tenant, model)).expect("templates");
    let weight = weight_requirement(&tenant, &origin);
    let animal = Requirement {
        input: (origin.patient, "asset"),
        required: (origin.required, origin.animal),
        ..weight
    };
    for (refused, expected) in [
        (
            Requirement { input: (origin.corrected, "number"), ..weight },
            "origin requirement names a variable that is no input",
        ),
        (
            Requirement { input: (origin.last, "number"), ..weight },
            "origin requirement names a variable that is no input",
        ),
        (
            Requirement { required: (origin.required, origin.animal), ..weight },
            "origin requirement kinds differ",
        ),
        (
            Requirement { required: (origin.required, origin.scratch), ..weight },
            "origin requirement on a value names a variable that is no output",
        ),
        (
            Requirement { required: (origin.required, origin.weight), ..animal },
            "origin requirement on an asset names a variable that is no asset",
        ),
        (
            Requirement { required: (origin.requiring, origin.last), ..weight },
            "origin requirement names a variable of its own template",
        ),
        (Requirement { presence: "forbidden", ..weight }, "origin_requirements_asset_only"),
        (Requirement { through_sources: true, ..weight }, "origin_requirements_asset_only"),
        (Requirement { maximum_age: Some(0), ..weight }, "origin_requirements_maximum_age"),
        (Requirement { maximum_age: Some(-1), ..weight }, "origin_requirements_maximum_age"),
        (
            Requirement { presence: "forbidden", maximum_age: Some(60), ..animal },
            "origin_requirements_maximum_age",
        ),
        (
            Requirement {
                presence: "hidden",
                maximum_age: Some(60),
                hidden: Some(origin.animal),
                ..animal
            },
            "origin_requirements_maximum_age",
        ),
        (
            Requirement { hidden: Some(origin.animal), ..animal },
            "origin_requirements_hidden_variable",
        ),
        (
            Requirement { presence: "forbidden", hidden: Some(origin.animal), ..animal },
            "origin_requirements_hidden_variable",
        ),
        (Requirement { presence: "hidden", ..animal }, "origin_requirements_hidden_variable"),
        (
            Requirement { input: (origin.animals, "asset_collection"), ..animal },
            "origin_requirements_no_collection",
        ),
    ] {
        assert_message(
            replica
                .write(|connection| insert_requirement(connection, &tenant, refused))
                .expect_err(expected),
            expected,
        );
    }
    replica
        .write(|connection| {
            insert_requirement(
                connection,
                &tenant,
                Requirement { maximum_age: Some(60), ..weight },
            )?;
            insert_requirement(
                connection,
                &tenant,
                Requirement { maximum_age: Some(60), ..animal },
            )?;
            insert_requirement(
                connection,
                &tenant,
                Requirement { presence: "forbidden", through_sources: true, ..animal },
            )?;
            insert_requirement(
                connection,
                &tenant,
                Requirement { presence: "hidden", hidden: Some(origin.weight), ..animal },
            )
        })
        .expect("a required value, a required, a forbidden and a hidden history");
}

/// Rows T375 and T480.
#[test]
fn authors_require_templates_they_read() {
    let (mut replica, tenant, model) = lookup_replica();
    let (origin, other, other_weight, stranger, unread, unread_weight) = replica
        .deliver(|connection| {
            let origin = insert_origin(connection, &tenant, model)?;
            let other = insert_template(connection, &tenant, "weigh again")?;
            let other_weight =
                insert_number_variable(connection, &tenant, other, "weight", "output", MILLIGRAMS)?;
            let stranger = Tenant::insert(connection);
            let unread = insert_template(connection, &stranger, "unread")?;
            let unread_weight = insert_number_variable(
                connection, &stranger, unread, "weight", "output", MILLIGRAMS,
            )?;
            Ok((origin, other, other_weight, stranger, unread, unread_weight))
        })
        .expect("producers of a weight");
    let weight = weight_requirement(&tenant, &origin);
    replica
        .write(|connection| {
            insert_requirement(connection, &tenant, weight)?;
            insert_requirement(
                connection,
                &tenant,
                Requirement { required: (other, other_weight), ..weight },
            )
        })
        .expect("two producers of one input");
    assert_message(
        replica
            .write(|connection| {
                insert_requirement(
                    connection,
                    &tenant,
                    Requirement { owner: &stranger, required: (unread, unread_weight), ..weight },
                )
            })
            .expect_err("unreadable template"),
        "new row violates row-level security policy",
    );
}

fn insert_condition(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    origin: &Origin,
    requirement: Uuid,
    function: &str,
) -> QueryResult<Uuid> {
    let condition = Uuid::new_v4();
    let organization = tenant.organization();
    insert_into(procedure_template_origin_conditions::table)
        .values((
            procedure_template_origin_conditions::namespace_id.eq(tenant.namespace()),
            procedure_template_origin_conditions::id.eq(condition),
            procedure_template_origin_conditions::organization_namespace_id
                .eq(organization.namespace_id),
            procedure_template_origin_conditions::organization_id.eq(organization.id),
            procedure_template_origin_conditions::requirement_namespace_id.eq(tenant.namespace()),
            procedure_template_origin_conditions::requirement_id.eq(requirement),
            procedure_template_origin_conditions::procedure_template_namespace_id
                .eq(tenant.namespace()),
            procedure_template_origin_conditions::procedure_template_id.eq(origin.requiring),
            procedure_template_origin_conditions::required_template_namespace_id
                .eq(tenant.namespace()),
            procedure_template_origin_conditions::required_template_id.eq(origin.required),
            procedure_template_origin_conditions::required_template_organization_namespace_id
                .eq(organization.namespace_id),
            procedure_template_origin_conditions::required_template_organization_id
                .eq(organization.id),
            procedure_template_origin_conditions::catalog_function_id.eq(function),
        ))
        .execute(connection)?;
    Ok(condition)
}

/// Adds to `condition` the argument at `position` naming one of the two
/// variables.
fn insert_condition_argument(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    origin: &Origin,
    condition: Uuid,
    position: i32,
    (of_origin, of_requiring): (Option<Uuid>, Option<Uuid>),
) -> QueryResult<usize> {
    let organization = tenant.organization();
    insert_into(procedure_template_origin_condition_arguments::table)
        .values((
            procedure_template_origin_condition_arguments::namespace_id.eq(tenant.namespace()),
            procedure_template_origin_condition_arguments::id.eq(Uuid::new_v4()),
            procedure_template_origin_condition_arguments::condition_namespace_id
                .eq(tenant.namespace()),
            procedure_template_origin_condition_arguments::condition_id.eq(condition),
            procedure_template_origin_condition_arguments::position.eq(position),
            procedure_template_origin_condition_arguments::organization_namespace_id
                .eq(organization.namespace_id),
            procedure_template_origin_condition_arguments::organization_id.eq(organization.id),
            procedure_template_origin_condition_arguments::procedure_template_namespace_id
                .eq(tenant.namespace()),
            procedure_template_origin_condition_arguments::procedure_template_id
                .eq(origin.requiring),
            procedure_template_origin_condition_arguments::required_template_namespace_id
                .eq(tenant.namespace()),
            procedure_template_origin_condition_arguments::required_template_id.eq(origin.required),
            procedure_template_origin_condition_arguments::required_template_organization_namespace_id.eq(organization.namespace_id),
            procedure_template_origin_condition_arguments::required_template_organization_id.eq(organization.id),
            procedure_template_origin_condition_arguments::origin_variable_namespace_id
                .eq(of_origin.map(|_| tenant.namespace())),
            procedure_template_origin_condition_arguments::origin_variable_id.eq(of_origin),
            procedure_template_origin_condition_arguments::requiring_variable_namespace_id
                .eq(of_requiring.map(|_| tenant.namespace())),
            procedure_template_origin_condition_arguments::requiring_variable_id.eq(of_requiring),
            procedure_template_origin_condition_arguments::fixed
                .eq(of_origin.is_none() && of_requiring.is_none()),
        ))
        .execute(connection)
}

/// Adds to `condition` on `function` the argument at `position` holding
/// `reading`, or `asset` with its model.
fn insert_fixed_condition_argument(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    origin: &Origin,
    (condition, function): (Uuid, &str),
    position: i32,
    (reading, asset): (&Reading, Option<Uuid>),
) -> QueryResult<Uuid> {
    insert_condition_argument(connection, tenant, origin, condition, position, (None, None))?;
    let value = Uuid::new_v4();
    let namespace = tenant.namespace();
    let organization = tenant.organization();
    let (owner_namespace, owner, parameter_namespace, parameter) =
        catalog_function_parameters::table
            .filter(catalog_function_parameters::catalog_function_id.eq(function))
            .filter(catalog_function_parameters::position.eq(position))
            .select((
                catalog_function_parameters::owner_namespace_id,
                catalog_function_parameters::owner_id,
                catalog_function_parameters::namespace_id,
                catalog_function_parameters::id,
            ))
            .first::<(Uuid, Uuid, Uuid, Uuid)>(connection)?;
    let (kind, storage) = value_declarations::table
        .find((owner_namespace, owner, parameter_namespace, parameter))
        .select((value_declarations::value_kind_id, value_declarations::storage_id))
        .first::<(String, ValueStorage)>(connection)?;
    insert_into(values::table)
        .values((
            values::namespace_id.eq(namespace),
            values::id.eq(value),
            values::organization_namespace_id.eq(organization.namespace_id),
            values::organization_id.eq(organization.id),
            values::resource_namespace_id.eq(namespace),
            values::resource_id.eq(origin.requiring),
            values::table_name_id.eq(TableKind::ProcedureTemplateOriginConditionValues),
            values::declaration_namespace_id.eq(parameter_namespace),
            values::declaration_id.eq(parameter),
            values::declaration_owner_namespace_id.eq(owner_namespace),
            values::declaration_owner_id.eq(owner),
            values::value_kind_id.eq(kind),
            values::storage_id.eq(storage),
            values::float_value.eq(reading.float),
            values::bound_asset_model_namespace_id.eq(reading.model.map(|_| namespace)),
            values::bound_asset_model_id.eq(reading.model),
            values::bound_asset_namespace_id.eq(asset.map(|_| namespace)),
            values::bound_asset_id.eq(asset),
        ))
        .execute(connection)?;
    insert_into(aps::procedure_template_origin_condition_values::table)
        .values((
            aps::procedure_template_origin_condition_values::namespace_id.eq(namespace),
            aps::procedure_template_origin_condition_values::id.eq(value),
            aps::procedure_template_origin_condition_values::organization_namespace_id
                .eq(organization.namespace_id),
            aps::procedure_template_origin_condition_values::organization_id.eq(organization.id),
            aps::procedure_template_origin_condition_values::procedure_template_namespace_id
                .eq(namespace),
            aps::procedure_template_origin_condition_values::procedure_template_id
                .eq(origin.requiring),
            aps::procedure_template_origin_condition_values::condition_namespace_id.eq(namespace),
            aps::procedure_template_origin_condition_values::condition_id.eq(condition),
            aps::procedure_template_origin_condition_values::catalog_function_id.eq(function),
            aps::procedure_template_origin_condition_values::position.eq(position),
            aps::procedure_template_origin_condition_values::declaration_owner_namespace_id
                .eq(owner_namespace),
            aps::procedure_template_origin_condition_values::declaration_owner_id.eq(owner),
            aps::procedure_template_origin_condition_values::declaration_namespace_id
                .eq(parameter_namespace),
            aps::procedure_template_origin_condition_values::declaration_id.eq(parameter),
        ))
        .execute(connection)?;
    Ok(value)
}

/// Rows T114 and T349.
#[test]
fn a_fixed_origin_argument_holds_its_asset() {
    let (mut replica, tenant, model) = lookup_replica();
    let (origin, condition, asset) = replica
        .deliver(|connection| {
            let origin = insert_origin(connection, &tenant, model)?;
            let requirement =
                insert_requirement(connection, &tenant, weight_requirement(&tenant, &origin))?;
            let condition =
                insert_condition(connection, &tenant, &origin, requirement, "same_asset")?;
            let asset = insert_asset(connection, &tenant, model, "reference animal")?;
            Ok((origin, condition, asset))
        })
        .expect("condition on the animal of the origin");
    let value = replica
        .write(|connection| {
            let sources = (Some(origin.animal), None);
            insert_condition_argument(connection, &tenant, &origin, condition, 1, sources)?;
            let fixed = (&Reading { model: Some(model), ..Reading::default() }, Some(asset));
            let called = (condition, "same_asset");
            insert_fixed_condition_argument(connection, &tenant, &origin, called, 2, fixed)
        })
        .expect("fixed animal");
    assert_eq!(
        values::table
            .find((tenant.namespace(), origin.requiring, tenant.namespace(), value))
            .select((values::bound_asset_model_id, values::bound_asset_id))
            .first::<(Option<Uuid>, Option<Uuid>)>(replica.connection())
            .expect("fixed animal"),
        (Some(model), Some(asset))
    );
}

/// Rows T344, T346, T347 and T348.
#[test]
fn origin_conditions_compare_the_two_runs() {
    let (mut replica, tenant, model) = lookup_replica();
    let (origin, foreign, requirement) = replica
        .deliver(|connection| {
            insert_function(
                connection,
                "example_derived",
                "derived",
                ("number", Some("any"), None),
                &[],
            )?;
            let origin = insert_origin(connection, &tenant, model)?;
            let other = insert_template(connection, &tenant, "other")?;
            let foreign =
                insert_number_variable(connection, &tenant, other, "mass", "output", MILLIGRAMS)?;
            let requirement =
                insert_requirement(connection, &tenant, weight_requirement(&tenant, &origin))?;
            Ok((origin, foreign, requirement))
        })
        .expect("requirement on a weight");
    assert_message(
        replica
            .write(|connection| {
                insert_condition(connection, &tenant, &origin, requirement, "example_derived")
            })
            .expect_err("derived function as a condition"),
        "function has incompatible result or use",
    );
    let condition = replica
        .write(|connection| insert_condition(connection, &tenant, &origin, requirement, "at_least"))
        .expect("condition");
    for (position, sources, expected) in [
        (1, (Some(foreign), None), "new row violates row-level security policy"),
        (
            2,
            (None, Some(origin.weight)),
            "origin condition argument is outside the requiring template",
        ),
        (1, (Some(origin.animal), None), "function argument is incompatible"),
        (2, (None, Some(origin.patient)), "function argument is incompatible"),
        (3, (Some(origin.weight), None), "function argument is incompatible"),
    ] {
        assert_message(
            replica
                .write(|connection| {
                    insert_condition_argument(
                        connection, &tenant, &origin, condition, position, sources,
                    )
                })
                .expect_err(expected),
            expected,
        );
    }
    replica
        .write(|connection| {
            insert_condition_argument(
                connection,
                &tenant,
                &origin,
                condition,
                1,
                (Some(origin.weight), None),
            )?;
            insert_condition_argument(
                connection,
                &tenant,
                &origin,
                condition,
                2,
                (None, Some(origin.load)),
            )
        })
        .expect("the origin weight compared with the load");
}

/// Row T349.
#[test]
fn fixed_origin_arguments_are_finite() {
    let (mut replica, tenant, _) = lookup_replica();
    assert_message(
        replica
            .deliver(|connection| {
                let template = insert_template(connection, &tenant, "fixed argument")?;
                let (owner_namespace, owner, namespace, parameter) = insert_parameter(connection)?;
                let organization = tenant.organization();
                insert_into(values::table)
                    .values((
                        values::namespace_id.eq(tenant.namespace()),
                        values::id.eq(Uuid::new_v4()),
                        values::organization_namespace_id.eq(organization.namespace_id),
                        values::organization_id.eq(organization.id),
                        values::resource_namespace_id.eq(tenant.namespace()),
                        values::resource_id.eq(template),
                        values::table_name_id.eq(TableKind::ProcedureTemplateOriginConditionValues),
                        values::declaration_namespace_id.eq(namespace),
                        values::declaration_id.eq(parameter),
                        values::declaration_owner_namespace_id.eq(owner_namespace),
                        values::declaration_owner_id.eq(owner),
                        values::value_kind_id.eq("number"),
                        values::storage_id.eq(ValueStorage::Float),
                        values::float_value.eq(f64::INFINITY),
                    ))
                    .execute(connection)
            })
            .expect_err("infinite argument"),
        "values_float_finite",
    );
}

/// Row T350.
#[test]
fn versions_keep_the_first_version_of_their_chain() {
    let (mut replica, tenant, _) = lookup_replica();
    let (first, unrelated) = replica
        .deliver(|connection| {
            let first = insert_template(connection, &tenant, "protocol")?;
            insert_variable(connection, &tenant, first, "label", "text", ValueStorage::Text)?;
            publish_template(connection, &tenant, first)?;
            Ok((first, insert_template(connection, &tenant, "unrelated")?))
        })
        .expect("first versions");
    let insert_version =
        |connection: &mut SqliteConnection, previous: Option<Uuid>, first_version| {
            let version = Uuid::new_v4();
            let organization = tenant.organization();
            let project = tenant.project();
            insert_resource(connection, &tenant, version)?;
            insert_into(procedure_templates::table)
                .values((
                    procedure_templates::namespace_id.eq(tenant.namespace()),
                    procedure_templates::id.eq(version),
                    procedure_templates::organization_namespace_id.eq(organization.namespace_id),
                    procedure_templates::organization_id.eq(organization.id),
                    procedure_templates::project_namespace_id.eq(project.namespace_id),
                    procedure_templates::project_id.eq(project.id),
                    procedure_templates::table_name_id.eq(TableKind::ProcedureTemplates),
                    procedure_templates::name.eq(if previous.is_some() {
                        "protocol"
                    } else {
                        "other protocol"
                    }),
                    procedure_templates::version.eq(if previous.is_some() { 2 } else { 1 }),
                    procedure_templates::previous_version_namespace_id
                        .eq(previous.map(|_| tenant.namespace())),
                    procedure_templates::previous_version_id.eq(previous),
                    procedure_templates::previous_version.eq(previous.map(|_| 1)),
                    procedure_templates::first_version_namespace_id.eq(tenant.namespace()),
                    procedure_templates::first_version_id.eq(first_version),
                    procedure_templates::live_namespace_id.eq(tenant.namespace()),
                    procedure_templates::live_id.eq(version),
                ))
                .execute(connection)
        };
    assert_message(
        replica
            .write(|connection| insert_version(connection, Some(first), unrelated))
            .expect_err("version of another chain"),
        "does not keep the first version of the version it follows",
    );
    assert_message(
        replica
            .write(|connection| insert_version(connection, None, unrelated))
            .expect_err("first version naming another template"),
        "procedure_templates_first_version_itself",
    );
    replica
        .write(|connection| insert_version(connection, Some(first), first))
        .expect("second version");
}

/// The server alone judges origins, so a publication it refuses stands on the
/// device until the server sends the draft back.
///
/// Row T353.
#[test]
fn a_publication_the_server_refuses_returns_to_a_draft() {
    let (mut replica, tenant, model) = lookup_replica();
    let (study, dose) = replica
        .deliver(|connection| {
            let required = insert_weighing(connection, &tenant, model, "weigh", false)?;
            let other = insert_weighing(connection, &tenant, model, "weigh elsewhere", false)?;
            let dosing = insert_template(connection, &tenant, "dose")?;
            let weight = insert_required_number(connection, &tenant, dosing, "weight", "input")?;
            insert_requirement(
                connection,
                &tenant,
                Requirement {
                    template: dosing,
                    input: (weight, "number"),
                    owner: &tenant,
                    required: (required.template, required.mass),
                    presence: "required",
                    through_sources: false,
                    maximum_age: None,
                    hidden: None,
                },
            )?;
            publish_template(connection, &tenant, dosing)?;
            let study = insert_template(connection, &tenant, "study")?;
            let mass = insert_required_number(connection, &tenant, study, "mass", "local")?;
            let weigh = insert_call(
                connection,
                &tenant,
                study,
                other.template,
                0,
                None,
                &[(other.mass, mass)],
            )?;
            let dose = insert_call(connection, &tenant, study, dosing, 1, None, &[(weight, mass)])?;
            insert_edge(connection, &tenant, study, (weigh, 0), (dose, 1))?;
            Ok((study, dose))
        })
        .expect("draft whose dose takes the mass of another template");
    let unbind = |connection: &mut SqliteConnection| {
        diesel::delete(
            procedure_template_call_bindings::table
                .filter(procedure_template_call_bindings::step_id.eq(dose)),
        )
        .execute(connection)
    };
    replica
        .write(|connection| publish_template(connection, &tenant, study))
        .expect("publication left to the server");
    replica.write(unbind).expect_err("published definition");
    replica
        .deliver(|connection| {
            update(procedure_templates::table.find((tenant.namespace(), study)))
                .set(procedure_templates::state_id.eq("draft"))
                .execute(connection)
        })
        .expect("draft sent back");
    let bindings = |connection: &mut SqliteConnection| {
        procedure_template_call_bindings::table
            .filter(procedure_template_call_bindings::step_id.eq(dose))
            .count()
            .get_result::<i64>(connection)
    };
    assert_eq!(replica.write(bindings).expect("bindings before the correction"), 1);
    replica.write(unbind).expect("draft open to its correction");
    assert_eq!(replica.write(bindings).expect("bindings after the correction"), 0);
}

/// Row T372.
#[test]
fn rules_do_not_read_the_origin_run() {
    let (mut replica, tenant, model) = lookup_replica();
    let body = replica
        .deliver(|connection| {
            let body = insert_body(connection, &tenant, model)?;
            let load = insert_number_variable(
                connection,
                &tenant,
                body.parent,
                "load",
                "input",
                MILLIGRAMS,
            )?;
            let origin = insert_template(connection, &tenant, "origin")?;
            let weight = insert_number_variable(
                connection, &tenant, origin, "weight", "output", MILLIGRAMS,
            )?;
            insert_requirement(
                connection,
                &tenant,
                Requirement {
                    template: body.parent,
                    input: (load, "number"),
                    owner: &tenant,
                    required: (origin, weight),
                    presence: "required",
                    through_sources: false,
                    maximum_age: None,
                    hidden: None,
                },
            )?;
            let rule = insert_rule(connection, &tenant, body.parent, &["weight"])?;
            set_failure_rule(connection, &tenant, body.parent, body.steps[1], Some(rule))?;
            Ok(body)
        })
        .expect("rule reading the origin weight");
    assert_message(
        replica
            .write(|connection| publish_template(connection, &tenant, body.parent))
            .expect_err("weight of the origin run"),
        "Failure rule of step step 1 of procedure template protocol reads weight, which the template does not declare",
    );
    replica
        .deliver(|connection| {
            let rule = insert_rule(connection, &tenant, body.parent, &["load"])?;
            set_failure_rule(connection, &tenant, body.parent, body.steps[1], Some(rule))
        })
        .expect("rule reading the weight the run takes");
    replica
        .write(|connection| publish_template(connection, &tenant, body.parent))
        .expect("weight passed as an input");
}

/// Lets `variable` of `template` hold no value, and gives it a default.
fn set_optional_value(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    template: Uuid,
    variable: Uuid,
    nullable: bool,
    default: Option<f64>,
) -> QueryResult<usize> {
    update(value_declarations::table.find((
        tenant.namespace(),
        template,
        tenant.namespace(),
        variable,
    )))
    .set((value_declarations::nullable.eq(nullable), value_declarations::default_float.eq(default)))
    .execute(connection)
}

/// Declares a number variable of `template` that always needs a value.
fn insert_required_number(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    template: Uuid,
    name: &str,
    direction: &str,
) -> QueryResult<Uuid> {
    let variable =
        insert_number_variable(connection, tenant, template, name, direction, MILLIGRAMS)?;
    set_optional_value(connection, tenant, template, variable, false, None)?;
    Ok(variable)
}

/// Computes `variable` of `template` with `function` over `arguments`.
fn insert_derivation(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    template: Uuid,
    variable: Uuid,
    function: &str,
    arguments: &[Uuid],
) -> QueryResult<()> {
    let organization = tenant.organization();
    insert_into(procedure_template_derived_variables::table)
        .values((
            procedure_template_derived_variables::variable_namespace_id.eq(tenant.namespace()),
            procedure_template_derived_variables::variable_id.eq(variable),
            procedure_template_derived_variables::resource_namespace_id.eq(tenant.namespace()),
            procedure_template_derived_variables::resource_id.eq(template),
            procedure_template_derived_variables::organization_namespace_id
                .eq(organization.namespace_id),
            procedure_template_derived_variables::organization_id.eq(organization.id),
            procedure_template_derived_variables::catalog_function_id.eq(function),
            procedure_template_derived_variables::result_kind_id.eq("number"),
        ))
        .execute(connection)?;
    for (position, argument) in (1_i32..).zip(arguments) {
        insert_into(procedure_template_derived_arguments::table)
            .values((
                procedure_template_derived_arguments::namespace_id.eq(tenant.namespace()),
                procedure_template_derived_arguments::id.eq(Uuid::new_v4()),
                procedure_template_derived_arguments::derived_variable_namespace_id
                    .eq(tenant.namespace()),
                procedure_template_derived_arguments::derived_variable_id.eq(variable),
                procedure_template_derived_arguments::catalog_function_id.eq(function),
                procedure_template_derived_arguments::position.eq(position),
                procedure_template_derived_arguments::resource_namespace_id.eq(tenant.namespace()),
                procedure_template_derived_arguments::resource_id.eq(template),
                procedure_template_derived_arguments::organization_namespace_id
                    .eq(organization.namespace_id),
                procedure_template_derived_arguments::organization_id.eq(organization.id),
                procedure_template_derived_arguments::argument_variable_namespace_id
                    .eq(tenant.namespace()),
                procedure_template_derived_arguments::argument_variable_id.eq(*argument),
            ))
            .execute(connection)?;
    }
    Ok(())
}

/// Inserts the functions `walk_mean`, over the values of a loop, and
/// `walk_sum`, over two values.
fn insert_walk_functions(connection: &mut SqliteConnection) -> QueryResult<()> {
    let result = ("number", Some("any"), None);
    insert_function(connection, "walk_mean", "derived", result, &[Parameter::number(1)])?;
    insert_function(
        connection,
        "walk_sum",
        "derived",
        result,
        &[Parameter::number(1), Parameter::number(2)],
    )?;
    update(
        catalog_function_parameters::table
            .filter(catalog_function_parameters::catalog_function_id.eq("walk_mean")),
    )
    .set(catalog_function_parameters::over_for_each.eq(true))
    .execute(connection)?;
    Ok(())
}

/// Inserts the step `position` of `parent` calling `child`, once per element
/// of `collection` when one is given, with each child variable of `bindings`
/// bound to a parent variable.
fn insert_call(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    parent: Uuid,
    child: Uuid,
    position: i32,
    collection: Option<Uuid>,
    bindings: &[(Uuid, Uuid)],
) -> QueryResult<Uuid> {
    let step = Uuid::new_v4();
    insert_step(connection, tenant, parent, step, position, collection)?;
    insert_alternative(connection, tenant, step, parent, child, 0)?;
    for (output, variable) in bindings {
        insert_call_binding(
            connection,
            tenant,
            step,
            parent,
            child,
            (child, *output),
            (parent, *variable),
        )?;
    }
    Ok(step)
}

/// The published template `name` with one sample `tube` and the output `mass`,
/// which may hold no value when `nullable`.
struct Weighing {
    template: Uuid,
    tube: Uuid,
    mass: Uuid,
}

fn insert_weighing(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    model: Uuid,
    name: &str,
    nullable: bool,
) -> QueryResult<Weighing> {
    let template = insert_template(connection, tenant, name)?;
    let tube = insert_asset_variable(connection, tenant, template, model, "tube", false)?;
    let mass = insert_required_number(connection, tenant, template, "mass", "output")?;
    set_optional_value(connection, tenant, template, mass, nullable, None)?;
    publish_template(connection, tenant, template)?;
    Ok(Weighing { template, tube, mass })
}

/// The draft `walk`. Step 0 writes `mass`, the first branch of step 1
/// `branch_value`, step 2 `each_value` per sample of `batch`, the optional
/// step 3 `maybe_value`, the non-blocking step 4 `aside_value`, step 5, run
/// for the samples failing step 2, `repair_value`, and step 6 `loose_value`
/// from an output that may hold no value. The failure rules of step 7, over
/// `batch`, and of step 8, over `others`, read `mass`.
struct Walk {
    template: Uuid,
    steps: [Uuid; 9],
    /// Failure rules of steps 7 and 8.
    rules: [Uuid; 2],
    second_branch: Weighing,
}

fn insert_walk(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    model: Uuid,
) -> QueryResult<Walk> {
    insert_walk_functions(connection)?;
    let weigh = insert_weighing(connection, tenant, model, "weigh", false)?;
    let second_branch = insert_weighing(connection, tenant, model, "weigh again", false)?;
    let loose = insert_weighing(connection, tenant, model, "weigh loosely", true)?;
    let template = insert_template(connection, tenant, "walk")?;
    let batch = insert_asset_variable(connection, tenant, template, model, "batch", true)?;
    let others = insert_asset_variable(connection, tenant, template, model, "others", true)?;
    let mut local =
        |name: &str| insert_required_number(connection, tenant, template, name, "local");
    let [mass, branch, each, maybe, aside, repair, loose_value, mean, total] = [
        local("mass")?,
        local("branch_value")?,
        local("each_value")?,
        local("maybe_value")?,
        local("aside_value")?,
        local("repair_value")?,
        local("loose_value")?,
        local("mean_value")?,
        local("total_mass")?,
    ];
    let second = insert_required_number(connection, tenant, template, "second_mass", "input")?;
    insert_derivation(connection, tenant, template, mean, "walk_mean", &[each])?;
    insert_derivation(connection, tenant, template, total, "walk_sum", &[mass, second])?;
    let mut call = |child: &Weighing, position, collection: Option<Uuid>, written: Option<Uuid>| {
        let bindings = collection
            .map(|samples| (child.tube, samples))
            .into_iter()
            .chain(written.map(|variable| (child.mass, variable)))
            .collect::<Vec<_>>();
        insert_call(connection, tenant, template, child.template, position, collection, &bindings)
    };
    let steps = [
        call(&weigh, 0, None, Some(mass))?,
        call(&weigh, 1, Some(batch), Some(branch))?,
        call(&weigh, 2, Some(batch), Some(each))?,
        call(&weigh, 3, None, Some(maybe))?,
        call(&weigh, 4, None, Some(aside))?,
        call(&weigh, 5, Some(batch), Some(repair))?,
        call(&loose, 6, None, Some(loose_value))?,
        call(&weigh, 7, Some(batch), None)?,
        call(&weigh, 8, Some(others), None)?,
    ];
    let again = second_branch.template;
    insert_alternative(connection, tenant, steps[1], template, again, 1)?;
    insert_call_binding(
        connection,
        tenant,
        steps[1],
        template,
        again,
        (again, second_branch.tube),
        (template, batch),
    )?;
    let condition = insert_rule(connection, tenant, template, &["mass"])?;
    set_alternative_rule(connection, tenant, steps[1], 0, Some(condition))?;
    for (step, (optional, blocking)) in [(steps[3], (true, true)), (steps[4], (false, false))] {
        update(procedure_template_steps::table.find((
            tenant.namespace(),
            template,
            tenant.namespace(),
            step,
        )))
        .set((
            procedure_template_steps::optional.eq(optional),
            procedure_template_steps::blocking.eq(blocking),
        ))
        .execute(connection)?;
    }
    for (predecessor, successor) in [(0_u8, 1_u8), (1, 2), (2, 3), (3, 4), (4, 6), (6, 7), (7, 8)] {
        insert_edge(
            connection,
            tenant,
            template,
            (steps[usize::from(predecessor)], predecessor.into()),
            (steps[usize::from(successor)], successor.into()),
        )?;
    }
    let rules = [
        insert_rule(connection, tenant, template, &["mass"])?,
        insert_rule(connection, tenant, template, &["mass"])?,
    ];
    set_failure_rule(connection, tenant, template, steps[7], Some(rules[0]))?;
    set_failure_rule(connection, tenant, template, steps[8], Some(rules[1]))?;
    insert_failure_default(connection, tenant, template)?;
    insert_statement(
        connection,
        tenant,
        template,
        Some(steps[2]),
        "failure",
        "step",
        None,
        Some(steps[5]),
    )?;
    Ok(Walk { template, steps, rules, second_branch })
}

/// One change to the draft `walk` before a client publishes it.
#[derive(Clone, Copy, Debug)]
enum Change {
    /// The failure rule of step 7 or 8 reads this name.
    Read(usize, &'static str),
    Nullable(&'static str),
    Default(&'static str),
    Output(&'static str),
    /// The second branch of step 1 writes this variable.
    SecondBranchWrites(&'static str),
    /// No edge orders step 7 after step 6.
    Unordered,
}

impl Change {
    fn apply(
        self,
        connection: &mut SqliteConnection,
        tenant: &Tenant,
        walk: &Walk,
    ) -> QueryResult<usize> {
        let mut named = |name: &str| {
            procedure_template_variables::table
                .filter(procedure_template_variables::procedure_template_id.eq(walk.template))
                .filter(procedure_template_variables::name.eq(name))
                .select(procedure_template_variables::id)
                .first::<Uuid>(connection)
        };
        match self {
            Self::Read(rule, name) => {
                update(
                    procedure_template_rule_reads::table
                        .filter(procedure_template_rule_reads::rule_id.eq(walk.rules[rule])),
                )
                .set(procedure_template_rule_reads::name.eq(name))
                .execute(connection)
            }
            Self::Nullable(name) => {
                let variable = named(name)?;
                set_optional_value(connection, tenant, walk.template, variable, true, None)
            }
            Self::Default(name) => {
                let variable = named(name)?;
                set_optional_value(connection, tenant, walk.template, variable, false, Some(5.0))
            }
            Self::Output(name) => {
                let variable = named(name)?;
                set_direction(connection, tenant, walk.template, variable, "output")
            }
            Self::SecondBranchWrites(name) => {
                let variable = named(name)?;
                insert_call_binding(
                    connection,
                    tenant,
                    walk.steps[1],
                    walk.template,
                    walk.second_branch.template,
                    (walk.second_branch.template, walk.second_branch.mass),
                    (walk.template, variable),
                )
            }
            Self::Unordered => {
                diesel::delete(
                    procedure_template_step_edges::table.filter(
                        procedure_template_step_edges::predecessor_step_id.eq(walk.steps[6]),
                    ),
                )
                .execute(connection)
            }
        }
    }
}

/// Publishes the draft `walk` as a client once `changes` are made to it.
fn publish_walk(changes: &[Change]) -> QueryResult<usize> {
    let (mut replica, tenant, model) = lookup_replica();
    let walk = replica
        .deliver(|connection| {
            let walk = insert_walk(connection, &tenant, model)?;
            for change in changes {
                change.apply(connection, &tenant, &walk)?;
            }
            Ok(walk)
        })
        .expect("draft walk");
    replica.write(|connection| publish_template(connection, &tenant, walk.template))
}

fn assert_walks_published(accepted: &[&[Change]]) {
    for changes in accepted {
        if let Err(error) = publish_walk(changes) {
            panic!("{changes:?}: {error}");
        }
    }
}

/// Each of `refused` leaves the last name it lists without a value on a path,
/// read by the failure rule of the step at the given position.
fn assert_walks_refused(refused: &[(&[Change], u8, &str, &str)]) {
    for (changes, step, name, path) in refused {
        let advice = if matches!(*name, "mean_value" | "total_mass") {
            "or move the rule."
        } else {
            "bind it on that path, or move the rule."
        };
        assert_message(
            publish_walk(changes).expect_err(name),
            &format!(
                "Failure rule of step step {step} of procedure template walk reads {name}, which no step writes on the path {path}. Give {name} a default or a nullable type, {advice}"
            ),
        );
    }
}

/// Rows T61 and T76.
#[test]
fn reads_name_what_the_template_declares() {
    assert_walks_published(&[&[Change::Read(0, "iteration")], &[Change::Read(0, "now")]]);
    assert_message(
        publish_walk(&[Change::Read(0, "absent")]).expect_err("undeclared name"),
        "Failure rule of step step 7 of procedure template walk reads absent, which the template does not declare",
    );
}

/// Rows T45, T77, T78, T79, T80, T81, T88, T93, T432, T433 and T434.
#[test]
fn rules_read_what_every_path_writes() {
    use Change::{Default, Nullable, Read, SecondBranchWrites, Unordered};
    assert_walks_published(&[
        &[],
        &[Read(0, "maybe_value"), Default("maybe_value")],
        &[Read(0, "maybe_value"), Nullable("maybe_value")],
        &[Read(0, "branch_value"), Default("branch_value")],
        &[Read(0, "branch_value"), SecondBranchWrites("branch_value")],
        &[Read(0, "each_value")],
        &[Read(1, "each_value"), Default("each_value")],
        &[Read(0, "aside_value"), Default("aside_value")],
        &[Read(0, "repair_value"), Nullable("repair_value")],
        &[Read(0, "loose_value"), Nullable("loose_value")],
    ]);
    assert_walks_refused(&[
        (&[Unordered], 7, "mass", "that reaches the rule before step step 0"),
        (&[Read(0, "branch_value")], 7, "branch_value", "that takes branch 1 of step step 1"),
        (&[Read(1, "each_value")], 8, "each_value", "where the for each of step step 2 is empty"),
        (&[Read(0, "maybe_value")], 7, "maybe_value", "that skips optional step step 3"),
        (&[Read(0, "aside_value")], 7, "aside_value", "that leaves non-blocking step step 4 open"),
        (
            &[Read(0, "repair_value")],
            7,
            "repair_value",
            "that never meets the case of statement step step 5",
        ),
        (
            &[Read(0, "loose_value")],
            7,
            "loose_value",
            "where output mass of step step 6 has no value",
        ),
    ]);
}

/// Rows T82 and T643.
#[test]
fn outputs_are_written_on_every_path() {
    use Change::{Default, Nullable, Output};
    assert_walks_published(&[
        &[Output("mass")],
        &[Output("maybe_value"), Default("maybe_value")],
        &[Output("maybe_value"), Nullable("maybe_value")],
    ]);
    assert_message(
        publish_walk(&[Output("maybe_value")]).expect_err("output of an optional step"),
        "procedure template walk leaves output maybe_value unwritten on the path that skips optional step step 3. Give maybe_value a default or a nullable type, or bind it on that path.",
    );
    assert_message(
        publish_walk(&[Output("total_mass"), Nullable("second_mass")])
            .expect_err("derived output over a nullable argument"),
        "procedure template walk leaves output total_mass unwritten on the path where its argument second_mass has no value. Give total_mass a default or a nullable type.",
    );
}

/// Rows T643 and T644.
#[test]
fn derived_values_need_their_arguments() {
    use Change::{Default, Nullable, Read};
    assert_walks_published(&[
        &[Read(0, "total_mass")],
        &[Read(0, "total_mass"), Nullable("second_mass"), Nullable("total_mass")],
        &[Read(0, "total_mass"), Nullable("second_mass"), Default("total_mass")],
        &[Read(0, "mean_value"), Nullable("mean_value")],
        &[Read(0, "mean_value"), Default("mean_value")],
    ]);
    assert_walks_refused(&[
        (
            &[Read(0, "total_mass"), Nullable("second_mass")],
            7,
            "total_mass",
            "where its argument second_mass has no value",
        ),
        (
            &[Read(0, "mean_value"), Default("each_value")],
            7,
            "mean_value",
            "where the for each of step step 2 is empty",
        ),
    ]);
}

macro_rules! assert_listed {
    ($replica:ident, $($table:ident => $expected:expr),+ $(,)?) => {$(
        assert_eq!(
            aps::$table::table
                .order(aps::$table::id)
                .select(aps::$table::id)
                .load::<String>($replica.connection())
                .expect(stringify!($table)),
            $expected
        );
    )+};
}

/// Row T7.
#[test]
fn a_device_holds_the_listed_vocabulary() {
    let mut replica = Replica::new();
    assert_listed!(
        replica,
        variable_directions => ["input", "local", "output"],
        decision_kinds => ["branch", "failure", "loop", "skip"],
        step_cases => ["failure"],
        statement_actions => ["instruction", "nothing", "step"],
        stop_kinds => ["ended"],
    );
}

/// Rows T7 and T88.
#[test]
fn steps_over_a_collection_state_their_failure() {
    let (mut replica, tenant, model) = lookup_replica();
    let walk = replica
        .deliver(|connection| {
            let walk = insert_walk(connection, &tenant, model)?;
            diesel::delete(
                procedure_template_statements::table
                    .filter(procedure_template_statements::procedure_template_id.eq(walk.template))
                    .filter(procedure_template_statements::step_id.is_null()),
            )
            .execute(connection)?;
            Ok(walk)
        })
        .expect("walk without a failure statement of its own");
    assert_message(
        replica
            .write(|connection| publish_template(connection, &tenant, walk.template))
            .expect_err("unstated failure"),
        "procedure template walk leaves the failure case of step step 1 unstated",
    );
    replica
        .deliver(|connection| {
            for position in [1, 5, 7, 8] {
                insert_statement(
                    connection,
                    &tenant,
                    walk.template,
                    Some(walk.steps[position]),
                    "failure",
                    "nothing",
                    None,
                    None,
                )?;
            }
            Ok(())
        })
        .expect("a statement of each step");
    replica
        .write(|connection| publish_template(connection, &tenant, walk.template))
        .expect("each step states its failure");
}

/// Row T90.
#[test]
fn a_published_definition_stays_as_published() {
    type Write = fn(&mut SqliteConnection, &Tenant, &Walk) -> QueryResult<usize>;
    let writes: [(&str, Write); 5] = [
        ("deleting a read", |connection, _, walk| {
            diesel::delete(
                procedure_template_rule_reads::table
                    .filter(procedure_template_rule_reads::rule_id.eq(walk.rules[0])),
            )
            .execute(connection)
        }),
        ("deleting a statement", |connection, _, walk| {
            diesel::delete(
                procedure_template_statements::table
                    .filter(procedure_template_statements::step_id.eq(walk.steps[2])),
            )
            .execute(connection)
        }),
        ("deleting a binding", |connection, _, walk| {
            diesel::delete(
                procedure_template_call_bindings::table
                    .filter(procedure_template_call_bindings::step_id.eq(walk.steps[6])),
            )
            .execute(connection)
        }),
        ("adding a rule", |connection, tenant, walk| {
            insert_rule(connection, tenant, walk.template, &["mass"]).map(|_| 1)
        }),
        ("adding a variable", |connection, tenant, walk| {
            insert_variable(
                connection,
                tenant,
                walk.template,
                "added",
                "boolean",
                ValueStorage::Boolean,
            )
            .map(|_| 1)
        }),
    ];
    for published in [false, true] {
        let (mut replica, tenant, model) = lookup_replica();
        let walk = replica
            .deliver(|connection| {
                let walk = insert_walk(connection, &tenant, model)?;
                if published {
                    publish_template(connection, &tenant, walk.template)?;
                }
                Ok(walk)
            })
            .expect("walk");
        for (description, write) in writes {
            let outcome = replica.write(|connection| write(connection, &tenant, &walk));
            if published {
                assert_message(
                    outcome.expect_err(description),
                    "is not a draft, so its definition cannot change",
                );
            } else {
                outcome.expect(description);
            }
        }
    }
}

/// Row T653.
#[test]
fn a_run_of_one_sample_binds_one_value() {
    for (output, load, refused) in
        [("mean", false, false), ("masses", false, true), ("masses", true, false)]
    {
        let (mut replica, tenant, model) = lookup_replica();
        let tubes = replica
            .deliver(|connection| {
                insert_walk_functions(connection)?;
                let weigh = insert_weighing(connection, &tenant, model, "weigh", false)?;
                let replicates = insert_template(connection, &tenant, "weigh replicates")?;
                let pieces =
                    insert_asset_variable(connection, &tenant, replicates, model, "pieces", true)?;
                let bound_to_batch = if load {
                    pieces
                } else {
                    insert_asset_variable(connection, &tenant, replicates, model, "tube", false)?
                };
                let [masses, mean] = ["masses", "mean"].map(|name| {
                    insert_number_variable(
                        connection, &tenant, replicates, name, "output", MILLIGRAMS,
                    )
                });
                let (masses, mean) = (masses?, mean?);
                insert_derivation(connection, &tenant, replicates, mean, "walk_mean", &[masses])?;
                insert_call(
                    connection,
                    &tenant,
                    replicates,
                    weigh.template,
                    0,
                    Some(pieces),
                    &[(weigh.tube, pieces), (weigh.mass, masses)],
                )?;
                insert_failure_default(connection, &tenant, replicates)?;
                publish_template(connection, &tenant, replicates)?;
                let tubes = insert_template(connection, &tenant, "tubes")?;
                let batch =
                    insert_asset_variable(connection, &tenant, tubes, model, "batch", true)?;
                let tube_mass = insert_number_variable(
                    connection,
                    &tenant,
                    tubes,
                    "tube_mass",
                    "local",
                    MILLIGRAMS,
                )?;
                let bound = if output == "mean" { mean } else { masses };
                insert_call(
                    connection,
                    &tenant,
                    tubes,
                    replicates,
                    0,
                    Some(batch),
                    &[(bound_to_batch, batch), (bound, tube_mass)],
                )?;
                insert_failure_default(connection, &tenant, tubes)?;
                Ok(tubes)
            })
            .expect(output);
        let outcome = replica.write(|connection| publish_template(connection, &tenant, tubes));
        if refused {
            assert_message(
                outcome.expect_err(output),
                "procedure template tubes binds output masses of a callee of step step 0, which holds one value per element of an inner for each",
            );
        } else {
            outcome.expect(output);
        }
    }
}

/// Row T685.
#[test]
fn a_step_iterates_a_collection_its_own_run_records() {
    for filled in [false, true] {
        let (mut replica, tenant, model) = lookup_replica();
        let parent = replica
            .deliver(|connection| {
                let weigh = insert_weighing(connection, &tenant, model, "weigh", false)?;
                let cut = insert_template(connection, &tenant, "cut")?;
                let cut_tube =
                    insert_asset_variable(connection, &tenant, cut, model, "tube", false)?;
                let cut_pieces =
                    insert_asset_variable(connection, &tenant, cut, model, "pieces", true)?;
                set_direction(connection, &tenant, cut, cut_pieces, "output")?;
                publish_template(connection, &tenant, cut)?;
                let parent = insert_template(connection, &tenant, "cut and weigh")?;
                let tube =
                    insert_asset_variable(connection, &tenant, parent, model, "tube", false)?;
                let pieces =
                    insert_asset_variable(connection, &tenant, parent, model, "pieces", true)?;
                set_direction(connection, &tenant, parent, pieces, "local")?;
                let bound = [(cut_tube, tube), (cut_pieces, pieces)];
                let bound = if filled { &bound[..] } else { &bound[..1] };
                insert_call(connection, &tenant, parent, cut, 0, None, bound)?;
                insert_call(
                    connection,
                    &tenant,
                    parent,
                    weigh.template,
                    1,
                    Some(pieces),
                    &[(weigh.tube, pieces)],
                )?;
                insert_failure_default(connection, &tenant, parent)?;
                Ok(parent)
            })
            .expect("a step that cuts and one that weighs each piece");
        let outcome = replica.write(|connection| publish_template(connection, &tenant, parent));
        if filled {
            assert_message(
                outcome.expect_err("collection of a callee"),
                "Step step 1 of procedure template cut and weigh iterates pieces, which an output of step step 0 fills, so no run of the template records it",
            );
        } else {
            outcome.expect("collection of the run itself");
        }
    }
}

/// Row T657.
#[test]
fn templates_call_at_most_four_deep() {
    let (mut replica, tenant, model) = lookup_replica();
    let mut callee = replica
        .deliver(|connection| insert_weighing(connection, &tenant, model, "weigh", false))
        .expect("weigh")
        .template;
    for depth in 1..=5 {
        let caller = replica
            .deliver(|connection| {
                let caller = insert_template(connection, &tenant, &format!("chain {depth}"))?;
                insert_call(connection, &tenant, caller, callee, 0, None, &[])?;
                Ok(caller)
            })
            .expect("caller");
        let outcome = replica.write(|connection| publish_template(connection, &tenant, caller));
        if depth < 5 {
            outcome.expect("chain of four calls");
        } else {
            assert_message(
                outcome.expect_err("chain of five calls"),
                "Step step 0 of procedure template chain 5 starts a chain of five calls, and a template calls at most four deep",
            );
        }
        callee = caller;
    }
}

/// A run of `template`.
#[derive(Clone, Copy, Debug)]
struct Run {
    id: Uuid,
    template: Uuid,
}

/// Starts a run of `template`, as the `step` of the run `parent` when one is
/// given.
fn insert_run(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    template: Uuid,
    caller: Option<(Run, Uuid)>,
) -> QueryResult<Run> {
    insert_run_over(connection, tenant, template, caller, None, 1, "in_progress")
}

/// Inserts a run of `template` at `pass` and `status`, over the asset of a
/// batch value when `sample` gives both.
fn insert_run_over(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    template: Uuid,
    caller: Option<(Run, Uuid)>,
    sample: Option<(Uuid, Uuid)>,
    pass: i64,
    status: &str,
) -> QueryResult<Run> {
    let run = Run { id: Uuid::new_v4(), template };
    let namespace = tenant.namespace();
    let organization = tenant.organization();
    let project = tenant.project();
    let (parent, step) = caller.unzip();
    let root = match parent {
        Some(parent) => {
            aps::procedures::table
                .find((namespace, parent.id))
                .select(aps::procedures::root_procedure_id)
                .first(connection)?
        }
        None => run.id,
    };
    insert_resource(connection, tenant, run.id)?;
    insert_into(aps::procedures::table)
        .values((
            aps::procedures::namespace_id.eq(namespace),
            aps::procedures::id.eq(run.id),
            aps::procedures::organization_namespace_id.eq(organization.namespace_id),
            aps::procedures::organization_id.eq(organization.id),
            aps::procedures::project_namespace_id.eq(project.namespace_id),
            aps::procedures::project_id.eq(project.id),
            aps::procedures::table_name_id.eq(TableKind::Procedures),
            aps::procedures::procedure_template_namespace_id.eq(namespace),
            aps::procedures::procedure_template_id.eq(template),
            aps::procedures::parent_procedure_namespace_id.eq(parent.map(|_| namespace)),
            aps::procedures::parent_procedure_id.eq(parent.map(|parent| parent.id)),
            aps::procedures::parent_template_namespace_id.eq(parent.map(|_| namespace)),
            aps::procedures::parent_template_id.eq(parent.map(|parent| parent.template)),
            aps::procedures::step_namespace_id.eq(step.map(|_| namespace)),
            aps::procedures::step_id.eq(step),
            aps::procedures::root_procedure_namespace_id.eq(namespace),
            aps::procedures::root_procedure_id.eq(root),
            aps::procedures::iteration.eq(pass),
            aps::procedures::for_each_value_namespace_id.eq(sample.map(|_| namespace)),
            aps::procedures::for_each_value_id.eq(sample.map(|(batch, _)| batch)),
            aps::procedures::for_each_asset_namespace_id.eq(sample.map(|_| namespace)),
            aps::procedures::for_each_asset_id.eq(sample.map(|(_, asset)| asset)),
            aps::procedures::status_id.eq(status),
            aps::procedures::started_at.eq((status == "in_progress").then(TimestampUTC::now)),
            aps::procedures::performed_by_id.eq(tenant.user()),
        ))
        .execute(connection)?;
    Ok(run)
}

/// The payload of a recorded value, one column per storage.
#[derive(Clone, Debug, Default, PartialEq, diesel::Queryable)]
struct Reading {
    float: Option<f64>,
    integer: Option<i64>,
    boolean: Option<bool>,
    text: Option<String>,
    instant: Option<TimestampUTC>,
    point: Option<GeographyValue>,
    uuid: Option<Uuid>,
    model: Option<Uuid>,
}

/// A value as a device sends it, with what it copies from its declaration.
struct NewValue {
    kind: String,
    storage: ValueStorage,
    role: Option<String>,
    maximum_length: Option<i32>,
    clock_checked: Option<bool>,
    reading: Reading,
    asset: Option<Uuid>,
    /// Pass of the repeated step a derived value covers.
    pass: i64,
}

/// Who records the values of a run, and where the template of the run lies.
struct Recorder<'a> {
    /// The tenant of the run.
    owner: &'a Tenant,
    /// Namespace of the template, and of the models and assets a value names.
    declarer: Uuid,
    /// Namespace the recorder creates in.
    namespace: Uuid,
    user: Option<Uuid>,
    /// Namespace and identifier of the recording installation.
    installation: Option<(Uuid, Uuid)>,
}

fn new_value(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    template: Uuid,
    variable: Uuid,
    reading: Reading,
) -> QueryResult<NewValue> {
    let (kind, storage, role, maximum_length, clock_checked) = value_declarations::table
        .find((tenant.namespace(), template, tenant.namespace(), variable))
        .select((
            value_declarations::value_kind_id,
            value_declarations::storage_id,
            value_declarations::role_id,
            value_declarations::maximum_length,
            value_declarations::clock_checked,
        ))
        .first(connection)?;
    Ok(NewValue {
        kind,
        storage,
        role,
        maximum_length,
        clock_checked,
        reading,
        asset: None,
        pass: 1,
    })
}

fn insert_value(
    connection: &mut SqliteConnection,
    recorder: &Recorder<'_>,
    run: Run,
    variable: Uuid,
    new: &NewValue,
) -> QueryResult<Uuid> {
    let value = Uuid::new_v4();
    let organization = recorder.owner.organization();
    let declarer = recorder.declarer;
    insert_into(values::table)
        .values((
            values::namespace_id.eq(recorder.namespace),
            values::id.eq(value),
            values::organization_namespace_id.eq(organization.namespace_id),
            values::organization_id.eq(organization.id),
            values::resource_namespace_id.eq(recorder.owner.namespace()),
            values::resource_id.eq(run.id),
            values::table_name_id.eq(TableKind::ProcedureValues),
            values::declaration_namespace_id.eq(declarer),
            values::declaration_id.eq(variable),
            values::declaration_owner_namespace_id.eq(declarer),
            values::declaration_owner_id.eq(run.template),
            values::value_kind_id.eq(&new.kind),
            values::storage_id.eq(new.storage),
            values::role_id.eq(new.role.as_deref()),
            values::maximum_length.eq(new.maximum_length),
            values::clock_checked.eq(new.clock_checked),
            values::float_value.eq(new.reading.float),
            values::integer_value.eq(new.reading.integer),
            values::boolean_value.eq(new.reading.boolean),
            values::text_value.eq(new.reading.text.as_deref()),
            values::instant_value.eq(new.reading.instant),
            values::point_value.eq(new.reading.point.as_ref()),
            values::uuid_value.eq(new.reading.uuid),
            values::bound_asset_model_namespace_id.eq(new.reading.model.map(|_| declarer)),
            values::bound_asset_model_id.eq(new.reading.model),
            values::bound_asset_namespace_id.eq(new.asset.map(|_| declarer)),
            values::bound_asset_id.eq(new.asset),
        ))
        .execute(connection)?;
    Ok(value)
}

/// Records `new` as the `version` of `variable` in `run`, as the tenant.
fn record_value(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    run: Run,
    variable: Uuid,
    version: i32,
    new: &NewValue,
) -> QueryResult<Uuid> {
    record_value_as(connection, tenant, run, variable, version, new, (Some(tenant.user()), None))
}

/// Records `new` as the `version` of `variable` in `run`, naming the `user`
/// and the `installation` as its recorders.
fn record_value_as(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    run: Run,
    variable: Uuid,
    version: i32,
    new: &NewValue,
    (user, installation): (Option<Uuid>, Option<Uuid>),
) -> QueryResult<Uuid> {
    let recorder = Recorder {
        owner: tenant,
        declarer: tenant.namespace(),
        namespace: tenant.namespace(),
        user,
        installation: installation.map(|installation| (tenant.namespace(), installation)),
    };
    record_by(connection, &recorder, run, variable, version, new)
}

/// Records `new` as the `version` of `variable` in `run`, as `recorder`.
fn record_by(
    connection: &mut SqliteConnection,
    recorder: &Recorder<'_>,
    run: Run,
    variable: Uuid,
    version: i32,
    new: &NewValue,
) -> QueryResult<Uuid> {
    let value = insert_value(connection, recorder, run, variable, new)?;
    let organization = recorder.owner.organization();
    let declarer = recorder.declarer;
    insert_into(procedure_values::table)
        .values((
            procedure_values::namespace_id.eq(recorder.namespace),
            procedure_values::id.eq(value),
            procedure_values::organization_namespace_id.eq(organization.namespace_id),
            procedure_values::organization_id.eq(organization.id),
            procedure_values::procedure_namespace_id.eq(recorder.owner.namespace()),
            procedure_values::procedure_id.eq(run.id),
            procedure_values::procedure_template_namespace_id.eq(declarer),
            procedure_values::procedure_template_id.eq(run.template),
            procedure_values::variable_namespace_id.eq(declarer),
            procedure_values::variable_id.eq(variable),
            procedure_values::iteration.eq(new.pass),
            procedure_values::version.eq(version),
            procedure_values::recorded_by_id.eq(recorder.user),
            procedure_values::recorded_by_installation_namespace_id
                .eq(recorder.installation.map(|(namespace, _)| namespace)),
            procedure_values::recorded_by_installation_id
                .eq(recorder.installation.map(|(_, installation)| installation)),
        ))
        .execute(connection)?;
    Ok(value)
}

/// Records the number `reading` as the `version` of `variable` in `run`.
fn record_number(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    run: Run,
    variable: Uuid,
    version: i32,
    reading: f64,
) -> QueryResult<Uuid> {
    let reading = Reading { float: Some(reading), ..Reading::default() };
    let new = new_value(connection, tenant, run.template, variable, reading)?;
    record_value(connection, tenant, run, variable, version, &new)
}

fn read_value(replica: &mut Replica, tenant: &Tenant, run: Run, value: Uuid) -> Reading {
    values::table
        .find((tenant.namespace(), run.id, tenant.namespace(), value))
        .select((
            values::float_value,
            values::integer_value,
            values::boolean_value,
            values::text_value,
            values::instant_value,
            values::point_value,
            values::uuid_value,
            values::bound_asset_model_id,
        ))
        .first(replica.connection())
        .expect("recorded value")
}

fn text(text: impl Into<String>) -> Reading {
    Reading { text: Some(text.into()), ..Reading::default() }
}

/// Ends `run` as completed.
fn complete_run(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    run: Run,
) -> QueryResult<usize> {
    update(aps::procedures::table.find((tenant.namespace(), run.id)))
        .set((
            aps::procedures::status_id.eq("completed"),
            aps::procedures::ended_at.eq(TimestampUTC::now()),
        ))
        .execute(connection)
}

/// A replica holding a run of a template with one variable per name, each of
/// the kind and storage given beside it.
fn replica_with_run<const N: usize>(
    variables: [(&str, ValueStorage); N],
) -> (Replica, Tenant, Uuid, Run, [Uuid; N]) {
    let (mut replica, tenant, model) = lookup_replica();
    let (run, variables) = replica
        .deliver(|connection| {
            let template = insert_template(connection, &tenant, "readings")?;
            let mut declared = [template; N];
            for (variable, (kind, storage)) in declared.iter_mut().zip(variables) {
                *variable = if kind == "asset" {
                    insert_asset_variable(connection, &tenant, template, model, kind, false)?
                } else {
                    insert_variable(connection, &tenant, template, kind, kind, storage)?
                };
            }
            publish_template(connection, &tenant, template)?;
            Ok((insert_run(connection, &tenant, template, None)?, declared))
        })
        .expect("run");
    (replica, tenant, model, run, variables)
}

/// Rows T94, T95, T96, T102, T103, T104, T105, T106, T107, T108, T112, T113,
/// T114, T115, T116, T117, T118, T435, T436 and T642.
#[test]
fn values_hold_the_payload_of_their_kind() {
    let kinds = [
        ("number", ValueStorage::Float),
        ("integer", ValueStorage::Integer),
        ("boolean", ValueStorage::Boolean),
        ("text", ValueStorage::Text),
        ("json", ValueStorage::Text),
        ("instant", ValueStorage::Instant),
        ("point", ValueStorage::Point),
        ("uuid", ValueStorage::Uuid),
        ("asset", ValueStorage::Asset),
    ];
    let (mut replica, tenant, model, run, variables) = replica_with_run(kinds);
    let variable = |kind: &str| {
        variables[kinds.iter().position(|(name, _)| *name == kind).expect("declared kind")]
    };
    let nested = |depth: usize| text("[".repeat(depth) + &"]".repeat(depth));
    let instant = "2126-01-01T00:00:00Z".parse::<TimestampUTC>().expect("instant");
    let readings = [
        ("number", Reading { float: Some(12.5), ..Reading::default() }),
        ("integer", Reading { integer: Some(i64::MAX), ..Reading::default() }),
        ("boolean", Reading { boolean: Some(false), ..Reading::default() }),
        ("text", text("x".repeat(4096))),
        ("json", text(r#"[{"minute":0,"b":5},{"minute":10,"b":95}]"#)),
        ("json", text(r#"[ {"b":5, "minute":0}, {"b":95, "minute":10} ]"#)),
        ("json", nested(1000)),
        ("instant", Reading { instant: Some(instant), ..Reading::default() }),
        (
            "point",
            Reading {
                point: Some(GeographyValue(Geometry::Point(Point::new(9.0, 45.0)))),
                ..Reading::default()
            },
        ),
        ("uuid", Reading { uuid: Some(Uuid::new_v4()), ..Reading::default() }),
        ("asset", Reading { model: Some(model), ..Reading::default() }),
    ];
    for (version, (kind, reading)) in (1..).zip(&readings) {
        let value = replica
            .write(|connection| {
                let new =
                    new_value(connection, &tenant, run.template, variable(kind), reading.clone())?;
                record_value(connection, &tenant, run, variable(kind), version, &new)
            })
            .expect(kind);
        assert_eq!(read_value(&mut replica, &tenant, run, value), *reading, "{kind}");
    }

    type Change = fn(&mut NewValue);
    let refused: [(&str, Change, &str); 18] = [
        ("number", |new| new.reading.float = None, "values_exact_storage"),
        // SQLite stores a float that is not a number as `NULL`.
        ("number", |new| new.reading.float = Some(f64::NAN), "values_exact_storage"),
        ("number", |new| new.reading.integer = Some(1), "values_exact_storage"),
        ("number", |new| new.reading.float = Some(f64::INFINITY), "values_float_finite"),
        ("number", |new| new.reading.float = Some(f64::NEG_INFINITY), "values_float_finite"),
        ("number", |new| new.role = Some("input".to_owned()), "values_kind_metadata"),
        ("integer", |new| new.reading = text("1"), "values_exact_storage"),
        ("boolean", |new| new.reading = text("true"), "values_exact_storage"),
        ("text", |new| new.reading = text("x".repeat(4097)), "values_text_length"),
        ("text", |new| new.maximum_length = None, "values_kind_metadata"),
        ("json", |new| new.reading = text("{\"minute\":"), "values_json"),
        ("json", |new| new.reading = text("[".repeat(1001) + &"]".repeat(1001)), "values_json"),
        ("instant", |new| new.reading = text("2126-01-01"), "values_exact_storage"),
        ("instant", |new| new.clock_checked = None, "values_kind_metadata"),
        ("point", |new| new.reading = text("POINT(9 45)"), "values_exact_storage"),
        ("uuid", |new| new.reading = text("identifier"), "values_exact_storage"),
        ("asset", |new| new.reading.model = None, "values_exact_storage"),
        ("asset", |new| new.role = None, "values_kind_metadata"),
    ];
    for (kind, change, constraint) in refused {
        let (_, reading) = readings.iter().find(|(name, _)| *name == kind).expect("reading");
        assert_message(
            replica
                .write(|connection| {
                    let mut new = new_value(
                        connection,
                        &tenant,
                        run.template,
                        variable(kind),
                        reading.clone(),
                    )?;
                    change(&mut new);
                    record_value(connection, &tenant, run, variable(kind), 100, &new)
                })
                .expect_err(constraint),
            constraint,
        );
    }
}

/// The server alone judges the clock, so a device stores what its own says.
///
/// Rows T101 and T111.
#[test]
fn clock_checked_instants_are_stored_unjudged() {
    let (mut replica, tenant, _) = lookup_replica();
    let (run, variable) = replica
        .deliver(|connection| {
            let template = insert_template(connection, &tenant, "readings")?;
            let variable = insert_variable(
                connection,
                &tenant,
                template,
                "opened_at",
                "instant",
                ValueStorage::Instant,
            )?;
            update(value_declarations::table.filter(value_declarations::id.eq(variable)))
                .set(value_declarations::clock_checked.eq(true))
                .execute(connection)?;
            publish_template(connection, &tenant, template)?;
            Ok((insert_run(connection, &tenant, template, None)?, variable))
        })
        .expect("run");
    let instant = "2126-01-01T00:00:00Z".parse::<TimestampUTC>().expect("instant");
    let reading = Reading { instant: Some(instant), ..Reading::default() };
    let value = replica
        .write(|connection| {
            let new = new_value(connection, &tenant, run.template, variable, reading.clone())?;
            assert_eq!(new.clock_checked, Some(true));
            record_value(connection, &tenant, run, variable, 1, &new)
        })
        .expect("instant past the clock of the server");
    assert_eq!(read_value(&mut replica, &tenant, run, value), reading);
}

/// Rows T22, T94 and T99.
#[test]
fn a_declared_choice_is_recorded() {
    let (mut replica, tenant, _) = lookup_replica();
    let (run, variable) = replica
        .deliver(|connection| {
            let template = insert_template(connection, &tenant, "readings")?;
            let variable = insert_variable(
                connection,
                &tenant,
                template,
                "color",
                "choice",
                ValueStorage::Text,
            )?;
            insert_choice(connection, &tenant, template, variable, "red", 1, false)?;
            publish_template(connection, &tenant, template)?;
            Ok((insert_run(connection, &tenant, template, None)?, variable))
        })
        .expect("run");
    let value = replica
        .write(|connection| {
            let new = new_value(connection, &tenant, run.template, variable, text("red"))?;
            record_value(connection, &tenant, run, variable, 1, &new)
        })
        .expect("declared choice");
    assert_eq!(read_value(&mut replica, &tenant, run, value), text("red"));
}

/// Rows T98 and T335.
#[test]
fn a_molecular_formula_is_recorded_only_when_it_parses() {
    let (mut replica, tenant, _, run, [variable]) =
        replica_with_run([("molecular_formula", ValueStorage::Text)]);
    let mut record = |version, formula: &str| {
        replica.write(|connection| {
            let new = new_value(connection, &tenant, run.template, variable, text(formula))?;
            record_value(connection, &tenant, run, variable, version, &new)
        })
    };
    let value = record(1, "C6H12O6").expect("glucose");
    for malformed in ["C6H12Ox", "", "glucose"] {
        assert_message(record(2, malformed).expect_err(malformed), "values_molecular_formula");
    }
    assert_eq!(read_value(&mut replica, &tenant, run, value), text("C6H12O6"));
}

/// Row T120.
#[test]
fn a_correction_appends_a_version() {
    let (mut replica, tenant, _, run, [variable]) =
        replica_with_run([("number", ValueStorage::Float)]);
    let [first, second] = [(1, 12.0), (2, 13.0)].map(|(version, reading)| {
        replica
            .write(|connection| record_number(connection, &tenant, run, variable, version, reading))
            .expect("version")
    });
    assert_message(
        replica
            .write(|connection| {
                update(values::table.filter(values::id.eq(first)))
                    .set(values::float_value.eq(14.0))
                    .execute(connection)
            })
            .expect_err("changed reading"),
        "not authorized",
    );
    assert_message(
        replica
            .write(|connection| {
                update(procedure_values::table.filter(procedure_values::id.eq(first)))
                    .set(procedure_values::version.eq(3))
                    .execute(connection)
            })
            .expect_err("changed version"),
        "not authorized",
    );
    for (value, reading) in [(first, 12.0), (second, 13.0)] {
        assert_eq!(read_value(&mut replica, &tenant, run, value).float, Some(reading));
    }
}

/// Rows T121 and T122.
#[test]
fn a_run_completes_with_its_output_and_takes_a_late_value() {
    let (mut replica, tenant, _) = lookup_replica();
    let (run, mass, late) = replica
        .deliver(|connection| {
            let template = insert_template(connection, &tenant, "weighing")?;
            let mass = insert_required_number(connection, &tenant, template, "mass", "output")?;
            let late =
                insert_number_variable(connection, &tenant, template, "late", "local", MILLIGRAMS)?;
            update(
                procedure_template_variables::table
                    .filter(procedure_template_variables::id.eq(late)),
            )
            .set(procedure_template_variables::fillable_after_close.eq(true))
            .execute(connection)?;
            publish_template(connection, &tenant, template)?;
            Ok((insert_run(connection, &tenant, template, None)?, mass, late))
        })
        .expect("run");
    replica
        .write(|connection| {
            record_number(connection, &tenant, run, mass, 1, 12.0)?;
            complete_run(connection, &tenant, run)
        })
        .expect("completion with the mass");
    assert_eq!(
        aps::procedures::table
            .find((tenant.namespace(), run.id))
            .select(aps::procedures::status_id)
            .first::<String>(replica.connection())
            .expect("status"),
        "completed"
    );
    let value = replica
        .write(|connection| record_number(connection, &tenant, run, late, 1, 5.0))
        .expect("late value");
    assert_eq!(read_value(&mut replica, &tenant, run, value).float, Some(5.0));
}

diesel::table! {
    /// The columns of the view `frame_values` the tests read.
    frame_values (procedure_id, variable_id, value_id) {
        procedure_id -> rosetta_uuid::diesel_impls::Uuid,
        variable_id -> rosetta_uuid::diesel_impls::Uuid,
        value_id -> rosetta_uuid::diesel_impls::Uuid,
        source_procedure_id -> Nullable<rosetta_uuid::diesel_impls::Uuid>,
        status_id -> Text,
        aborted -> Bool,
        sample_asset_id -> Nullable<rosetta_uuid::diesel_impls::Uuid>,
        iteration -> Nullable<BigInt>,
    }
}

allow_tables_to_appear_in_same_query!(frame_values, values);

/// Rows T36 and T658.
#[test]
fn a_value_is_read_through_four_calls() {
    let (mut replica, tenant, model) = lookup_replica();
    let runs = replica
        .deliver(|connection| {
            let weighing = insert_weighing(connection, &tenant, model, "level 0", false)?;
            let mut levels = vec![(weighing.template, weighing.mass, None)];
            for level in 1..=4 {
                let (callee, output, _) = levels[level - 1];
                let caller = insert_template(connection, &tenant, &format!("level {level}"))?;
                let mass = insert_required_number(connection, &tenant, caller, "mass", "output")?;
                let step =
                    insert_call(connection, &tenant, caller, callee, 0, None, &[(output, mass)])?;
                publish_template(connection, &tenant, caller)?;
                levels.push((caller, mass, Some(step)));
            }
            let mut runs = Vec::new();
            let mut caller = None;
            for (template, mass, step) in levels.into_iter().rev() {
                let run = insert_run(connection, &tenant, template, caller)?;
                caller = step.map(|step| (run, step));
                runs.push((run, mass));
            }
            Ok(runs)
        })
        .expect("chain of four calls");
    let (weighing, mass) = *runs.last().expect("weighing");
    let value = replica
        .write(|connection| record_number(connection, &tenant, weighing, mass, 1, 12.0))
        .expect("mass");
    for (run, variable) in runs {
        assert_eq!(
            frame_values::table
                .filter(frame_values::procedure_id.eq(run.id))
                .select((
                    frame_values::variable_id,
                    frame_values::value_id,
                    frame_values::source_procedure_id,
                ))
                .load::<(Uuid, Uuid, Option<Uuid>)>(replica.connection())
                .expect("frame"),
            [(variable, value, Some(weighing.id))]
        );
    }
}

/// Inserts the asset `name` of `model`.
fn insert_asset(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    model: Uuid,
    name: &str,
) -> QueryResult<Uuid> {
    let asset = Uuid::new_v4();
    let organization = tenant.organization();
    insert_resource(connection, tenant, asset)?;
    insert_into(assets::table)
        .values((
            assets::namespace_id.eq(tenant.namespace()),
            assets::id.eq(asset),
            assets::organization_namespace_id.eq(organization.namespace_id),
            assets::organization_id.eq(organization.id),
            assets::project_namespace_id.eq(tenant.project().namespace_id),
            assets::project_id.eq(tenant.project().id),
            assets::table_name_id.eq(TableKind::Assets),
            assets::model_namespace_id.eq(tenant.namespace()),
            assets::model_id.eq(model),
            assets::model_organization_namespace_id.eq(organization.namespace_id),
            assets::model_organization_id.eq(organization.id),
            assets::name.eq(name),
        ))
        .execute(connection)?;
    Ok(asset)
}

/// Stores the number `reading` on `model` for the property `declaration` of
/// `declaring`.
fn store_model_number(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    model: Uuid,
    (declaring, declaration): (Uuid, Uuid),
    reading: f64,
) -> QueryResult<usize> {
    let namespace = tenant.namespace();
    let organization = tenant.organization();
    let declared = (namespace, declaring, namespace, declaration);
    let table = TableKind::ModelPropertyValues;
    let value = insert_owned_number(connection, tenant, model, table, declared, reading)?;
    insert_into(model_property_values::table)
        .values((
            model_property_values::namespace_id.eq(namespace),
            model_property_values::id.eq(value),
            model_property_values::organization_namespace_id.eq(organization.namespace_id),
            model_property_values::organization_id.eq(organization.id),
            model_property_values::asset_model_namespace_id.eq(namespace),
            model_property_values::asset_model_id.eq(model),
            model_property_values::declaration_namespace_id.eq(namespace),
            model_property_values::declaration_id.eq(declaration),
            model_property_values::declaration_model_namespace_id.eq(namespace),
            model_property_values::declaration_model_id.eq(declaring),
        ))
        .execute(connection)
}

/// Stores `reading` for `asset` as the `version` of the property `declaration`
/// of `model` holding from `holds_from`, written by the run and variable of
/// `writer` or by hand.
fn measure(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    asset: Uuid,
    (model, declaration): (Uuid, Uuid),
    (holds_from, version): (TimestampUTC, i32),
    reading: f64,
    writer: Option<(Run, Uuid)>,
) -> QueryResult<Uuid> {
    let namespace = tenant.namespace();
    let organization = tenant.organization();
    let declared = (namespace, model, namespace, declaration);
    let table = TableKind::AssetPropertyValues;
    let value = insert_owned_number(connection, tenant, asset, table, declared, reading)?;
    let written = writer.map(|_| namespace);
    insert_into(asset_property_values::table)
        .values((
            asset_property_values::namespace_id.eq(namespace),
            asset_property_values::id.eq(value),
            asset_property_values::organization_namespace_id.eq(organization.namespace_id),
            asset_property_values::organization_id.eq(organization.id),
            asset_property_values::asset_namespace_id.eq(namespace),
            asset_property_values::asset_id.eq(asset),
            asset_property_values::declaration_namespace_id.eq(namespace),
            asset_property_values::declaration_id.eq(declaration),
            asset_property_values::declaration_model_namespace_id.eq(namespace),
            asset_property_values::declaration_model_id.eq(model),
            asset_property_values::holds_from.eq(holds_from),
            asset_property_values::version.eq(version),
            asset_property_values::writing_procedure_namespace_id.eq(written),
            asset_property_values::writing_procedure_id.eq(writer.map(|(run, _)| run.id)),
            asset_property_values::writing_procedure_template_namespace_id.eq(written),
            asset_property_values::writing_procedure_template_id
                .eq(writer.map(|(run, _)| run.template)),
            asset_property_values::writing_variable_namespace_id.eq(written),
            asset_property_values::writing_variable_id.eq(writer.map(|(_, variable)| variable)),
        ))
        .execute(connection)?;
    Ok(value)
}

/// Rows T114, T115, T118, T124, T376, T380, T482, T512, T513, T514, T515, T516
/// and T517.
#[test]
fn a_run_reads_the_properties_of_its_asset() {
    let (mut replica, tenant, model) = lookup_replica();
    let namespace = tenant.namespace();
    let (weigh, spin, coated, asset, [tare, volume], [capacity, empty, weighed]) = replica
        .deliver(|connection| {
            let coated = insert_model(connection, &tenant, "coated tube", Some(model))?;
            insert_ancestor(connection, &tenant, model, model, None)?;
            insert_ancestor(connection, &tenant, coated, coated, None)?;
            insert_ancestor(connection, &tenant, coated, model, Some(model))?;
            let tare = insert_property(connection, &tenant, model, "number", ValueStorage::Float)?;
            update(
                model_property_declarations::table.filter(model_property_declarations::id.eq(tare)),
            )
            .set((
                model_property_declarations::name.eq("tare"),
                model_property_declarations::applies_to_assets.eq(true),
            ))
            .execute(connection)?;
            let volume =
                insert_property(connection, &tenant, model, "number", ValueStorage::Float)?;
            let template = insert_template(connection, &tenant, "weigh the empty tube")?;
            let tube = insert_asset_variable(connection, &tenant, template, model, "tube", false)?;
            let mut numbers = [template; 3];
            for (number, (name, direction, property, writes)) in numbers.iter_mut().zip([
                ("capacity", "local", volume, false),
                ("empty", "local", tare, false),
                ("weighed", "output", tare, true),
            ]) {
                *number = insert_variable(
                    connection,
                    &tenant,
                    template,
                    name,
                    "number",
                    ValueStorage::Float,
                )?;
                set_direction(connection, &tenant, template, *number, direction)?;
                let row = PropertyVariable {
                    variable: (*number, "number", ""),
                    asset: (tube, "asset"),
                    property: (model, property),
                    writes,
                };
                insert_property_variable(connection, &tenant, template, row)?;
            }
            store_model_number(connection, &tenant, model, (model, volume), 15.0)?;
            publish_template(connection, &tenant, template)?;
            let spin = insert_template(connection, &tenant, "spin the tube")?;
            let spun = insert_asset_variable(connection, &tenant, spin, model, "tube", false)?;
            let counterweight = insert_variable(
                connection,
                &tenant,
                spin,
                "counterweight",
                "number",
                ValueStorage::Float,
            )?;
            set_direction(connection, &tenant, spin, counterweight, "local")?;
            let row = PropertyVariable {
                variable: (counterweight, "number", ""),
                asset: (spun, "asset"),
                property: (model, tare),
                writes: false,
            };
            insert_property_variable(connection, &tenant, spin, row)?;
            publish_template(connection, &tenant, spin)?;
            let asset = insert_asset(connection, &tenant, coated, "coated tube 1")?;
            let spin = ((spin, spun), counterweight);
            Ok(((template, tube), spin, coated, asset, [tare, volume], numbers))
        })
        .expect("templates reading and writing properties");
    let start = |replica: &mut Replica, (template, tube): (Uuid, Uuid), held: Option<Uuid>| {
        replica
            .deliver(|connection| {
                let run = insert_run(connection, &tenant, template, None)?;
                let reading = Reading { model: Some(coated), ..Reading::default() };
                let new = new_value(connection, &tenant, template, tube, reading)?;
                let value = record_value(connection, &tenant, run, tube, 1, &new)?;
                update(values::table.find((namespace, run.id, namespace, value)))
                    .set((
                        values::bound_asset_namespace_id.eq(held.map(|_| namespace)),
                        values::bound_asset_id.eq(held),
                    ))
                    .execute(connection)?;
                Ok(run)
            })
            .expect("run holding a tube")
    };
    let read = |replica: &mut Replica, run: Run, variable: Uuid| {
        frame_values::table
            .inner_join(values::table.on(values::id.eq(frame_values::value_id)))
            .filter(frame_values::procedure_id.eq(run.id))
            .filter(frame_values::variable_id.eq(variable))
            .select((values::float_value, frame_values::source_procedure_id))
            .load::<(Option<f64>, Option<Uuid>)>(replica.connection())
            .expect("frame")
    };

    let of_a_model = start(&mut replica, weigh, None);
    assert_eq!(read(&mut replica, of_a_model, capacity), [(Some(15.0), None)]);
    assert_eq!(read(&mut replica, of_a_model, empty), []);

    let weighing = start(&mut replica, weigh, Some(asset));
    let measure_tare = |replica: &mut Replica,
                        holds_from: TimestampUTC,
                        version,
                        reading,
                        writer| {
        replica.write(|connection| {
            let property = (model, tare);
            measure(connection, &tenant, asset, property, (holds_from, version), reading, writer)
        })
    };
    let [january, february, later] =
        ["2026-01-01T00:00:00Z", "2026-02-01T00:00:00Z", "2100-01-01T00:00:00Z"]
            .map(|instant| instant.parse::<TimestampUTC>().expect("instant"));
    for (holds_from, version, reading) in
        [(january, 1, 2.0), (february, 1, 3.0), (february, 2, 4.0), (later, 1, 5.0)]
    {
        measure_tare(&mut replica, holds_from, version, reading, None).expect("measured tare");
    }
    let error = measure_tare(&mut replica, february, 2, 6.0, None)
        .expect_err("second value of one version");
    assert!(
        matches!(error, Error::DatabaseError(DatabaseErrorKind::UniqueViolation, _)),
        "{error}"
    );
    let writer = Some((weighing, weighed));
    measure_tare(&mut replica, TimestampUTC::now(), 1, 7.0, writer).expect("written tare");
    assert_eq!(read(&mut replica, weighing, empty), [(Some(4.0), None)]);
    assert_eq!(read(&mut replica, weighing, weighed), [(Some(7.0), Some(weighing.id))]);

    let next = start(&mut replica, weigh, Some(asset));
    assert_eq!(read(&mut replica, next, empty), [(Some(7.0), Some(weighing.id))]);
    assert_eq!(read(&mut replica, next, capacity), [(Some(15.0), None)]);
    let (spin, counterweight) = spin;
    let spinning = start(&mut replica, spin, Some(asset));
    assert_eq!(read(&mut replica, spinning, counterweight), [(Some(7.0), Some(weighing.id))]);

    replica
        .write(|connection| store_model_number(connection, &tenant, coated, (model, volume), 20.0))
        .expect("volume of the coated tube");
    assert_eq!(read(&mut replica, next, capacity), [(Some(20.0), None)]);
    measure_tare(&mut replica, february, 3, 4.5, None).expect("corrected tare");
    assert_eq!(read(&mut replica, weighing, empty), [(Some(4.5), None)]);
}

/// Row T517.
#[test]
fn a_new_measurement_flags_no_earlier_decision() {
    let mut run = DecisionRun::new();
    let tube = run.tubes[0];
    let weigh = (run.weigh.template, run.weigh.mass);
    let hand = run.hand.template;
    let DecisionRun { replica, tenant, .. } = &mut run;
    let property = replica
        .deliver(|connection| {
            let model = assets::table
                .filter(assets::id.eq(tube))
                .select(assets::model_id)
                .first::<Uuid>(connection)?;
            let tare = insert_property(connection, tenant, model, "number", ValueStorage::Float)?;
            update(
                model_property_declarations::table.filter(model_property_declarations::id.eq(tare)),
            )
            .set(model_property_declarations::applies_to_assets.eq(true))
            .execute(connection)?;
            Ok((model, tare))
        })
        .expect("a tare measured on each tube");
    let measure_tare = |run: &mut DecisionRun, holds_from: &str, version, reading| {
        let holds_from = holds_from.parse::<TimestampUTC>().expect("instant");
        let DecisionRun { replica, tenant, .. } = run;
        replica
            .write(|connection| {
                let holding = (holds_from, version);
                measure(connection, tenant, tube, property, holding, reading, None)
            })
            .expect("measured tare")
    };
    let march = measure_tare(&mut run, "2026-03-01T00:00:00Z", 1, 2.0);
    run.perform(0, weigh, (0, 1), Some(20.0)).expect("weighing");
    let choice = Outcome::Branch(hand, Some(hand));
    let decision = run.settle(1, (tube, 1, 1), choice, None).expect("choice");
    let holder = Run { id: tube, template: hand };
    run.read(decision, "tare", &[Form::Stored(holder, march)]).expect("read of the tare");
    measure_tare(&mut run, "2026-06-01T00:00:00Z", 1, 3.0);
    assert_eq!(run.flags(), []);
    let corrected = measure_tare(&mut run, "2026-03-01T00:00:00Z", 2, 2.5);
    assert_eq!(run.flags(), [(decision, corrected)]);
}

/// Row T382.
#[test]
fn a_model_holds_its_properties_in_their_units() {
    let (mut replica, tenant, model) = lookup_replica();
    let (numbers, media_type) = replica
        .deliver(|connection| {
            let mut numbers = Vec::new();
            for unit in [MILLIGRAMS, ("volume", "m3", "mL"), ("length", "m", "mm")] {
                let property =
                    insert_property(connection, &tenant, model, "number", ValueStorage::Float)?;
                set_unit(connection, &tenant, model, property, unit)?;
                update(
                    model_property_declarations::table
                        .filter(model_property_declarations::id.eq(property)),
                )
                .set(model_property_declarations::name.eq(unit.0))
                .execute(connection)?;
                numbers.push((property, unit.2));
            }
            let media_type =
                insert_property(connection, &tenant, model, "text", ValueStorage::Text)?;
            Ok((numbers, media_type))
        })
        .expect("mass, volume, diameter and media type");
    replica
        .write(|connection| {
            for (property, _) in &numbers {
                store_model_number(connection, &tenant, model, (model, *property), 15.0)?;
            }
            store_property(connection, &tenant, model, media_type, Payload::Text("image/png"))
        })
        .expect("properties of the model");
    for (property, unit) in numbers {
        assert_eq!(
            values::table
                .inner_join(
                    value_declarations::table.on(value_declarations::id.eq(values::declaration_id)),
                )
                .filter(values::declaration_id.eq(property))
                .select((values::float_value, value_declarations::unit))
                .first::<(Option<f64>, Option<String>)>(replica.connection())
                .expect("property"),
            (Some(15.0), Some(unit.to_owned()))
        );
    }
    assert_eq!(
        values::table
            .filter(values::declaration_id.eq(media_type))
            .select(values::text_value)
            .first::<Option<String>>(replica.connection())
            .expect("media type"),
        Some("image/png".to_owned())
    );
}

/// Row T443.
#[test]
fn the_recorder_of_a_value_is_its_caller() {
    let (mut replica, tenant, _, run, [variable]) =
        replica_with_run([("boolean", ValueStorage::Boolean)]);
    let (caller, other) = (tenant.user(), Uuid::new_v4());
    replica.deliver(|connection| insert_user(connection, other)).expect("other user");
    let mut record = |recorders| {
        replica.write(|connection| {
            let reading = Reading { boolean: Some(true), ..Reading::default() };
            let new = new_value(connection, &tenant, run.template, variable, reading)?;
            record_value_as(connection, &tenant, run, variable, 1, &new, recorders)
        })
    };
    assert_message(
        record((Some(other), None)).expect_err("another person"),
        "new row violates row-level security policy",
    );
    assert_message(
        record((Some(caller), Some(Uuid::new_v4()))).expect_err("a person and an installation"),
        "procedure_values_one_recorder",
    );
    record((Some(caller), None)).expect("the caller");
    // The policy refuses a client first, so a delivery reaches the check.
    assert_message(
        replica
            .deliver(|connection| {
                let reading = Reading { boolean: Some(true), ..Reading::default() };
                let new = new_value(connection, &tenant, run.template, variable, reading)?;
                record_value_as(connection, &tenant, run, variable, 2, &new, (None, None))
            })
            .expect_err("neither a person nor an installation"),
        "procedure_values_one_recorder",
    );
}

/// An app installed in the organization of a tenant.
struct Installation {
    app: Uuid,
    id: Uuid,
    /// Namespace the installation creates in.
    owned: Uuid,
}

/// Installs an app in the organization of `tenant` as its administrator.
fn insert_installation(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
) -> QueryResult<Installation> {
    let [app, id, owned] = std::array::from_fn(|_| Uuid::new_v4());
    let namespace = tenant.namespace();
    let organization = tenant.organization();
    insert_into(aps::grantees::table)
        .values((
            aps::grantees::namespace_id.eq(namespace),
            aps::grantees::id.eq(id),
            aps::grantees::kind.eq(GranteeKind::Installation),
        ))
        .execute(connection)?;
    insert_into(aps::apps::table)
        .values((
            aps::apps::namespace_id.eq(namespace),
            aps::apps::id.eq(app),
            aps::apps::organization_namespace_id.eq(organization.namespace_id),
            aps::apps::organization_id.eq(organization.id),
            aps::apps::name.eq("balance recorder"),
        ))
        .execute(connection)?;
    insert_into(aps::app_list_versions::table)
        .values((
            aps::app_list_versions::app_namespace_id.eq(namespace),
            aps::app_list_versions::app_id.eq(app),
            aps::app_list_versions::organization_namespace_id.eq(organization.namespace_id),
            aps::app_list_versions::organization_id.eq(organization.id),
            aps::app_list_versions::version.eq(1),
        ))
        .execute(connection)?;
    insert_into(aps::app_installations::table)
        .values((
            aps::app_installations::namespace_id.eq(namespace),
            aps::app_installations::id.eq(id),
            aps::app_installations::app_namespace_id.eq(namespace),
            aps::app_installations::app_id.eq(app),
            aps::app_installations::organization_namespace_id.eq(organization.namespace_id),
            aps::app_installations::organization_id.eq(organization.id),
            aps::app_installations::owned_namespace_id.eq(owned),
            aps::app_installations::accepted_version.eq(1),
        ))
        .execute(connection)?;
    for kind in [
        ResourceKind::Organization,
        ResourceKind::Folder,
        ResourceKind::Project,
        ResourceKind::Ownable,
    ] {
        insert_into(aps::installation_permissions::table)
            .values((
                aps::installation_permissions::installation_namespace_id.eq(namespace),
                aps::installation_permissions::installation_id.eq(id),
                aps::installation_permissions::organization_namespace_id
                    .eq(organization.namespace_id),
                aps::installation_permissions::organization_id.eq(organization.id),
                aps::installation_permissions::kind.eq(kind),
                aps::installation_permissions::max_role.eq(Role::Admin),
            ))
            .execute(connection)?;
    }
    insert_into(aps::grants::table)
        .values((
            aps::grants::resource_namespace_id.eq(organization.namespace_id),
            aps::grants::resource_id.eq(organization.id),
            aps::grants::resource_kind.eq(ResourceKind::Organization),
            aps::grants::organization_namespace_id.eq(organization.namespace_id),
            aps::grants::organization_id.eq(organization.id),
            aps::grants::grantee_namespace_id.eq(namespace),
            aps::grants::grantee_id.eq(id),
            aps::grants::grantee_kind.eq(GranteeKind::Installation),
            aps::grants::role.eq(Role::Admin),
        ))
        .execute(connection)?;
    Ok(Installation { app, id, owned })
}

/// The settings of `installation`, which reads every table and writes the
/// tables `written` names.
fn installation_settings(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    installation: &Installation,
    written: &[&str],
) -> QueryResult<ReplicaSettings> {
    let read = diesel::select(sql::<Text>(
        "(SELECT group_concat(name || ':read') FROM sqlite_master WHERE type IN ('table', 'view'))",
    ))
    .get_result::<String>(connection)?;
    let bot_list = written.iter().fold(read, |list, table| format!("{list},{table}:insert"));
    Ok(ReplicaSettings {
        installation: Some((tenant.namespace(), installation.id)),
        app: Some((tenant.namespace(), installation.app)),
        bot_list: Some(bot_list),
        ..ReplicaSettings::default()
    })
}

/// Row T443.
#[test]
fn an_installation_records_under_its_own_identity() {
    let (mut replica, tenant, _) = lookup_replica_for(CallerKind::BotInstallation);
    let (run, mass, installation, settings) = replica
        .deliver(|connection| {
            let template = insert_template(connection, &tenant, "weigh")?;
            let mass = insert_required_number(connection, &tenant, template, "mass", "output")?;
            publish_template(connection, &tenant, template)?;
            let run = insert_run(connection, &tenant, template, None)?;
            let installation = insert_installation(connection, &tenant)?;
            let written = ["values", "procedure_values"];
            let settings = installation_settings(connection, &tenant, &installation, &written)?;
            Ok((run, mass, installation, settings))
        })
        .expect("a run and an installed app");
    replica.set_settings(settings);
    let identity = Some((tenant.namespace(), installation.id));
    let mut record = |user, installation_named| {
        replica.write(|connection| {
            let recorder = Recorder {
                owner: &tenant,
                declarer: tenant.namespace(),
                namespace: installation.owned,
                user,
                installation: installation_named,
            };
            let reading = Reading { float: Some(12.0), ..Reading::default() };
            let new = new_value(connection, &tenant, run.template, mass, reading)?;
            record_by(connection, &recorder, run, mass, 1, &new)
        })
    };
    assert_message(
        record(Some(tenant.user()), None).expect_err("the identity of a person"),
        REFUSED_ROW,
    );
    assert_message(record(None, None).expect_err("no identity"), REFUSED_ROW);
    let value = record(None, identity).expect("the identity of the installation");
    assert_eq!(
        procedure_values::table
            .filter(procedure_values::id.eq(value))
            .select((
                procedure_values::recorded_by_id,
                procedure_values::recorded_by_installation_id
            ))
            .first::<(Option<Uuid>, Option<Uuid>)>(replica.connection())
            .expect("recorder"),
        (None, Some(installation.id))
    );
}

/// Row T438.
#[test]
fn a_client_deletes_values_of_a_model_and_none_of_a_run() {
    let (mut replica, tenant, model) = lookup_replica();
    let (run, recorded, property, (asset, measured)) = replica
        .deliver(|connection| {
            let template = insert_template(connection, &tenant, "readings")?;
            let mass =
                insert_number_variable(connection, &tenant, template, "mass", "local", MILLIGRAMS)?;
            publish_template(connection, &tenant, template)?;
            let run = insert_run(connection, &tenant, template, None)?;
            let recorded = record_number(connection, &tenant, run, mass, 1, 12.0)?;
            let declaration =
                insert_property(connection, &tenant, model, "text", ValueStorage::Text)?;
            let property =
                store_property(connection, &tenant, model, declaration, Payload::Text("glass"))?;
            let tare = insert_property(connection, &tenant, model, "number", ValueStorage::Float)?;
            let asset = insert_asset(connection, &tenant, model, "tube")?;
            let held = (TimestampUTC::now(), 1);
            let measured = measure(connection, &tenant, asset, (model, tare), held, 2.0, None)?;
            Ok((run, recorded, property, (asset, measured)))
        })
        .expect("a value of a run, one of a model and one of an asset");
    for (owner, value, kept) in [(run.id, recorded, 1), (model, property, 0), (asset, measured, 1)]
    {
        let key = (tenant.namespace(), owner, tenant.namespace(), value);
        replica
            .write(|connection| diesel::delete(values::table.find(key)).execute(connection))
            .expect("deletion");
        assert_eq!(
            values::table
                .find(key)
                .count()
                .get_result::<i64>(replica.connection())
                .expect("stored values"),
            kept
        );
    }
}

/// Rows T114, T115, T118, T381, T482 and T483.
#[test]
fn an_unused_model_takes_one_value_of_a_property() {
    let (mut replica, tenant, model) = lookup_replica();
    let [declaration, later] = replica
        .deliver(|connection| {
            Ok([
                insert_property(connection, &tenant, model, "text", ValueStorage::Text)?,
                insert_property(connection, &tenant, model, "uuid", ValueStorage::Uuid)?,
            ])
        })
        .expect("properties");
    let store = |replica: &mut Replica, material: &str| {
        replica.write(|connection| {
            store_property(connection, &tenant, model, declaration, Payload::Text(material))
        })
    };
    let count = |replica: &mut Replica| {
        values::table
            .filter(values::resource_id.eq(model))
            .count()
            .get_result::<i64>(replica.connection())
            .expect("stored values")
    };
    let glass = store(&mut replica, "glass").expect("first value");
    let error = store(&mut replica, "steel").expect_err("second value of one property");
    assert!(
        matches!(error, Error::DatabaseError(DatabaseErrorKind::UniqueViolation, _)),
        "{error}"
    );
    let key = (tenant.namespace(), model, tenant.namespace(), glass);
    replica
        .write(|connection| diesel::delete(values::table.find(key)).execute(connection))
        .expect("value of an unused model");
    assert_eq!(count(&mut replica), 0);
    // The cascade runs on the server, whose deletion of the owner row reaches
    // the device.
    replica
        .deliver(|connection| {
            diesel::delete(model_property_values::table.filter(model_property_values::id.eq(glass)))
                .execute(connection)
        })
        .expect("cascade of the server");
    let steel = store(&mut replica, "steel").expect("value after the deletion");

    replica
        .deliver(|connection| {
            update(asset_models::table.find((tenant.namespace(), model)))
                .set(asset_models::properties_frozen.eq(true))
                .execute(connection)
        })
        .expect("first use");
    assert_message(
        replica
            .write(|connection| {
                let identifier = Payload::Identifier(Uuid::new_v4());
                store_property(connection, &tenant, model, later, identifier)
            })
            .expect_err("further property of a used model"),
        "Model property is in use",
    );
    let key = (tenant.namespace(), model, tenant.namespace(), steel);
    assert_message(
        replica
            .write(|connection| diesel::delete(values::table.find(key)).execute(connection))
            .expect_err("property of a used model"),
        "Model property is in use",
    );
    assert_eq!(count(&mut replica), 1);
}

/// Row T654.
#[test]
fn a_device_attaches_a_file_and_then_names_it() {
    let (mut replica, tenant, model) = lookup_replica();
    let organization = tenant.organization();
    let namespace = tenant.namespace();
    let asset = replica
        .deliver(|connection| insert_asset(connection, &tenant, model, "scan"))
        .expect("asset");
    replica
        .write(|connection| {
            insert_into(aps::connetto_file_attachments::table)
                .values((
                    aps::connetto_file_attachments::organization_namespace_id
                        .eq(organization.namespace_id),
                    aps::connetto_file_attachments::organization_id.eq(organization.id),
                    aps::connetto_file_attachments::resource_namespace_id.eq(namespace),
                    aps::connetto_file_attachments::resource_id.eq(asset),
                    aps::connetto_file_attachments::file_id.eq(vec![0xab; 32]),
                    aps::connetto_file_attachments::attached_by_user_id.eq(tenant.user()),
                ))
                .execute(connection)?;
            insert_into(aps::digital_assets::table)
                .values((
                    aps::digital_assets::namespace_id.eq(namespace),
                    aps::digital_assets::id.eq(asset),
                    aps::digital_assets::organization_namespace_id.eq(organization.namespace_id),
                    aps::digital_assets::organization_id.eq(organization.id),
                    aps::digital_assets::digital_asset_model_namespace_id.eq(namespace),
                    aps::digital_assets::digital_asset_model_id.eq(model),
                    aps::digital_assets::digital_asset_model_organization_namespace_id
                        .eq(organization.namespace_id),
                    aps::digital_assets::digital_asset_model_organization_id.eq(organization.id),
                    aps::digital_assets::file_id.eq(vec![0xab; 32]),
                ))
                .execute(connection)
        })
        .expect("attached file named by its digital asset");
    assert_eq!(
        aps::connetto_file_attachments::table
            .inner_join(
                aps::digital_assets::table.on(aps::digital_assets::id
                    .eq(aps::connetto_file_attachments::resource_id)
                    .and(aps::digital_assets::file_id.eq(aps::connetto_file_attachments::file_id))),
            )
            .select(aps::digital_assets::id)
            .load::<Uuid>(replica.connection())
            .expect("digital assets with their file"),
        [asset]
    );
}

/// Rows T654 and T655.
#[test]
fn a_digital_asset_names_a_file_of_32_bytes() {
    let (mut replica, tenant, model) = lookup_replica();
    let organization = tenant.organization();
    let mut name_file = |length: usize| {
        replica.deliver(|connection| {
            let asset = Uuid::new_v4();
            insert_resource(connection, &tenant, asset)?;
            insert_into(aps::digital_assets::table)
                .values((
                    aps::digital_assets::namespace_id.eq(tenant.namespace()),
                    aps::digital_assets::id.eq(asset),
                    aps::digital_assets::organization_namespace_id.eq(organization.namespace_id),
                    aps::digital_assets::organization_id.eq(organization.id),
                    aps::digital_assets::digital_asset_model_namespace_id.eq(tenant.namespace()),
                    aps::digital_assets::digital_asset_model_id.eq(model),
                    aps::digital_assets::digital_asset_model_organization_namespace_id
                        .eq(organization.namespace_id),
                    aps::digital_assets::digital_asset_model_organization_id.eq(organization.id),
                    aps::digital_assets::file_id.eq(vec![0xab; length]),
                ))
                .execute(connection)
        })
    };
    name_file(32).expect("identity of a file attached nowhere");
    for length in [0, 31, 33] {
        assert_message(
            name_file(length).expect_err("identity of another length"),
            "digital_assets_file_id_length",
        );
    }
}

/// Refuses a change to `table`, which the replica holds read-only until a
/// client may write some row of it.
fn assert_unwritable(table: &str, outcome: QueryResult<usize>) {
    let Error::DatabaseError(_, information) = outcome.expect_err(table) else {
        panic!("{table} is refused by the database");
    };
    let message = information.message();
    assert!(
        message.contains("not authorized")
            || message == format!("cannot modify {table} because it is a view"),
        "{message}"
    );
}

macro_rules! assert_kept {
    ($replica:ident, $($table:ident),+ $(,)?) => {$(
        assert_unwritable(stringify!($table), $replica.write(|connection| {
            update(aps::$table::table)
                .set(aps::$table::id.eq(aps::$table::id))
                .execute(connection)
        }));
        assert_unwritable(stringify!($table), $replica.write(|connection| {
            diesel::delete(aps::$table::table).execute(connection)
        }));
    )+};
}

/// Row T439.
#[test]
fn rows_that_stay_take_no_update_and_no_delete() {
    let mut replica = Replica::new();
    assert_kept!(
        replica,
        procedure_value_corrections,
        value_deviations,
        procedure_step_stops,
        procedure_step_stop_samples,
        procedure_stop_reversals,
        procedure_bound_values,
        procedure_decision_evaluations,
        procedure_origin_flags,
    );
}

/// Stores the number `reading` of the declaration `declared` as a value `table`
/// holds for `owner`, without its owner row.
fn insert_owned_number(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    owner: Uuid,
    table: TableKind,
    declared: (Uuid, Uuid, Uuid, Uuid),
    reading: f64,
) -> QueryResult<Uuid> {
    let value = Uuid::new_v4();
    let organization = tenant.organization();
    let (declaration_owner_namespace, declaration_owner, declaration_namespace, declaration) =
        declared;
    insert_into(values::table)
        .values((
            values::namespace_id.eq(tenant.namespace()),
            values::id.eq(value),
            values::organization_namespace_id.eq(organization.namespace_id),
            values::organization_id.eq(organization.id),
            values::resource_namespace_id.eq(tenant.namespace()),
            values::resource_id.eq(owner),
            values::table_name_id.eq(table),
            values::declaration_owner_namespace_id.eq(declaration_owner_namespace),
            values::declaration_owner_id.eq(declaration_owner),
            values::declaration_namespace_id.eq(declaration_namespace),
            values::declaration_id.eq(declaration),
            values::value_kind_id.eq("number"),
            values::storage_id.eq(ValueStorage::Float),
            values::float_value.eq(reading),
        ))
        .execute(connection)?;
    Ok(value)
}

/// Rows T46, T349, T382 and T613.
#[test]
fn properties_and_arguments_stay_in_their_range() {
    let (mut replica, tenant, model) = lookup_replica();
    let (template, asset, variable, property, parameter) = replica
        .deliver(|connection| {
            let child = insert_template(connection, &tenant, "child")?;
            let variable =
                insert_variable(connection, &tenant, child, "mass", "number", ValueStorage::Float)?;
            let template = insert_template(connection, &tenant, "parent")?;
            let property =
                insert_property(connection, &tenant, model, "number", ValueStorage::Float)?;
            let asset = Uuid::new_v4();
            insert_resource(connection, &tenant, asset)?;
            let namespace = tenant.namespace();
            Ok((
                template,
                asset,
                (namespace, child, namespace, variable),
                (namespace, model, namespace, property),
                insert_parameter(connection)?,
            ))
        })
        .expect("declarations from 1 to 100");
    for (owner, table, declared) in [
        (template, TableKind::ProcedureTemplateArgumentValues, variable),
        (template, TableKind::ProcedureTemplateOriginConditionValues, parameter),
        (template, TableKind::ProcedureTemplateConstraintArgumentValues, parameter),
        (model, TableKind::ModelPropertyValues, property),
        (asset, TableKind::AssetPropertyValues, property),
    ] {
        for reading in [1.0, 100.0] {
            replica
                .write(|connection| {
                    insert_owned_number(connection, &tenant, owner, table, declared, reading)
                })
                .expect("bound of the range");
        }
        for reading in [0.5, 100.5] {
            assert_message(
                replica
                    .write(|connection| {
                        insert_owned_number(connection, &tenant, owner, table, declared, reading)
                    })
                    .expect_err("value outside the range"),
                "Property or argument is outside its declared range",
            );
        }
    }
}

/// Rows T114, T611 and T612.
#[test]
fn fixed_constraint_arguments_freeze_at_publication() {
    let (mut replica, tenant, _) = lookup_replica();
    let (template, declared) = replica
        .deliver(|connection| {
            Ok((insert_template(connection, &tenant, "limits")?, insert_parameter(connection)?))
        })
        .expect("draft");
    let fix = |replica: &mut Replica, position: i32| {
        replica.write(|connection| {
            let table = TableKind::ProcedureTemplateConstraintArgumentValues;
            let value =
                insert_owned_number(connection, &tenant, template, table, declared, 2.0)?;
            let organization = tenant.organization();
            insert_into(aps::procedure_template_constraint_argument_values::table)
                .values((
                    aps::procedure_template_constraint_argument_values::namespace_id
                        .eq(tenant.namespace()),
                    aps::procedure_template_constraint_argument_values::id.eq(value),
                    aps::procedure_template_constraint_argument_values::organization_namespace_id
                        .eq(organization.namespace_id),
                    aps::procedure_template_constraint_argument_values::organization_id
                        .eq(organization.id),
                    aps::procedure_template_constraint_argument_values::procedure_template_namespace_id
                        .eq(tenant.namespace()),
                    aps::procedure_template_constraint_argument_values::procedure_template_id
                        .eq(template),
                    aps::procedure_template_constraint_argument_values::constraint_namespace_id
                        .eq(tenant.namespace()),
                    aps::procedure_template_constraint_argument_values::constraint_id
                        .eq(Uuid::new_v4()),
                    aps::procedure_template_constraint_argument_values::catalog_function_id
                        .eq("bounded_count"),
                    aps::procedure_template_constraint_argument_values::position.eq(position),
                    aps::procedure_template_constraint_argument_values::declaration_owner_namespace_id
                        .eq(declared.0),
                    aps::procedure_template_constraint_argument_values::declaration_owner_id
                        .eq(declared.1),
                    aps::procedure_template_constraint_argument_values::declaration_namespace_id
                        .eq(declared.2),
                    aps::procedure_template_constraint_argument_values::declaration_id
                        .eq(declared.3),
                ))
                .execute(connection)
        })
    };
    let of_template = values::resource_id.eq(template);
    for _ in 0..2 {
        fix(&mut replica, 1).expect("argument of a draft");
        assert_eq!(
            values::table
                .filter(of_template)
                .select(values::float_value)
                .load::<Option<f64>>(replica.connection())
                .expect("fixed argument"),
            [Some(2.0)]
        );
        replica
            .write(|connection| {
                diesel::delete(values::table.filter(of_template)).execute(connection)
            })
            .expect("argument of a draft taken back");
        // The server deletes the owner row with its value.
        replica
            .deliver(|connection| {
                diesel::delete(aps::procedure_template_constraint_argument_values::table)
                    .execute(connection)
            })
            .expect("cascade of the server");
    }
    fix(&mut replica, 1).expect("replaced argument of a draft");
    replica
        .deliver(|connection| publish_template(connection, &tenant, template))
        .expect("publication");
    assert_message(
        fix(&mut replica, 2).expect_err("argument of a published template"),
        "is not a draft, so its definition cannot change",
    );
    assert_message(
        replica
            .write(|connection| {
                diesel::delete(values::table.filter(values::resource_id.eq(template)))
                    .execute(connection)
            })
            .expect_err("deleted argument of a published template"),
        "is not a draft, so its definition cannot change",
    );
}

/// Records the load `samples` of `run`, each at its pass over the `batch` of
/// the run `caller`.
fn record_load(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    (run, load): (Run, Uuid),
    (caller, batch): (Run, Uuid),
    samples: &[(Uuid, i64)],
) -> QueryResult<Uuid> {
    let new = new_value(connection, tenant, run.template, load, Reading::default())?;
    let value = record_value(connection, tenant, run, load, 1, &new)?;
    for (sample, pass) in samples {
        load_sample(connection, tenant, (run, value), (caller, batch), *sample, *pass)?;
    }
    Ok(value)
}

/// Lists `sample` of the `batch` of the run `caller` in the load `value` of
/// `run`, at `pass`.
fn load_sample(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    (run, value): (Run, Uuid),
    (caller, batch): (Run, Uuid),
    sample: Uuid,
    pass: i64,
) -> QueryResult<usize> {
    let namespace = tenant.namespace();
    let organization = tenant.organization();
    insert_into(aps::procedure_load_samples::table)
        .values((
            aps::procedure_load_samples::namespace_id.eq(namespace),
            aps::procedure_load_samples::id.eq(Uuid::new_v4()),
            aps::procedure_load_samples::organization_namespace_id.eq(organization.namespace_id),
            aps::procedure_load_samples::organization_id.eq(organization.id),
            aps::procedure_load_samples::load_namespace_id.eq(namespace),
            aps::procedure_load_samples::load_id.eq(value),
            aps::procedure_load_samples::load_resource_namespace_id.eq(namespace),
            aps::procedure_load_samples::load_resource_id.eq(run.id),
            aps::procedure_load_samples::asset_namespace_id.eq(namespace),
            aps::procedure_load_samples::asset_id.eq(sample),
            aps::procedure_load_samples::batch_namespace_id.eq(namespace),
            aps::procedure_load_samples::batch_id.eq(batch),
            aps::procedure_load_samples::batch_resource_namespace_id.eq(namespace),
            aps::procedure_load_samples::batch_resource_id.eq(caller.id),
            aps::procedure_load_samples::iteration.eq(pass),
        ))
        .execute(connection)
}

/// One load is aborted, and its samples dry in a second one that weighs each,
/// beside a load of another sample.
///
/// Rows T149, T160, T161, T437, T441 and T442.
#[test]
fn an_output_of_a_load_holds_one_value_per_sample() {
    let (mut replica, tenant, model) = lookup_replica();
    let (batch, samples, [dry_mass, speed, duration], decisions) = replica
        .deliver(|connection| {
            let weigh = insert_weighing(connection, &tenant, model, "weigh", false)?;
            let dry = insert_template(connection, &tenant, "dry")?;
            let load = insert_asset_variable(connection, &tenant, dry, model, "load", true)?;
            let batch = insert_template(connection, &tenant, "batch")?;
            let tubes = insert_asset_variable(connection, &tenant, batch, model, "tubes", true)?;
            let mut declared = [[batch; 3]; 2];
            for (variables, template) in declared.iter_mut().zip([dry, batch]) {
                for (variable, name) in variables.iter_mut().zip(["dry_mass", "speed", "duration"])
                {
                    *variable = insert_number_variable(
                        connection, &tenant, template, name, "output", MILLIGRAMS,
                    )?;
                }
            }
            let [[mass_of_load, speed_of_load, duration_of_load], read] = declared;
            let weigh_each = insert_call(
                connection,
                &tenant,
                dry,
                weigh.template,
                0,
                Some(load),
                &[(weigh.tube, load), (weigh.mass, mass_of_load)],
            )?;
            let dry_loads = insert_call(
                connection,
                &tenant,
                batch,
                dry,
                0,
                Some(tubes),
                &[
                    (load, tubes),
                    (mass_of_load, read[0]),
                    (speed_of_load, read[1]),
                    (duration_of_load, read[2]),
                ],
            )?;
            for template in [dry, batch] {
                publish_template(connection, &tenant, template)?;
            }
            let run = insert_run(connection, &tenant, batch, None)?;
            let new = new_value(connection, &tenant, batch, tubes, Reading::default())?;
            let tubes = record_value(connection, &tenant, run, tubes, 1, &new)?;
            let mut samples = [(tubes, 1), (tubes, 1), (tubes, 2), (tubes, 1)];
            for ((sample, _), position) in samples.iter_mut().zip(1..) {
                let name = format!("tube {position}");
                *sample = insert_asset(connection, &tenant, model, &name)?;
                insert_element(connection, &tenant, (run, tubes), Some(*sample), position)?;
            }
            for (aborted, reading, minutes, loaded, masses) in [
                (true, 900.0, 5.0, 0..3, &[][..]),
                (false, 1200.0, 10.0, 0..3, &[11.0, 12.0, 13.0]),
                (false, 1500.0, 20.0, 3..4, &[14.0]),
            ] {
                let loaded = &samples[loaded];
                let drying = insert_run(connection, &tenant, dry, Some((run, dry_loads)))?;
                let held = record_load(connection, &tenant, (drying, load), (run, tubes), loaded)?;
                record_number(connection, &tenant, drying, speed_of_load, 1, reading)?;
                record_number(connection, &tenant, drying, duration_of_load, 1, minutes)?;
                if aborted {
                    update(aps::procedures::table.find((tenant.namespace(), drying.id)))
                        .set((
                            aps::procedures::status_id.eq("aborted"),
                            aps::procedures::ended_at.eq(TimestampUTC::now()),
                            aps::procedures::note.eq("The oven lost power."),
                        ))
                        .execute(connection)?;
                    continue;
                }
                for ((sample, _), reading) in loaded.iter().zip(masses) {
                    let weighing = insert_run(
                        connection,
                        &tenant,
                        weigh.template,
                        Some((drying, weigh_each)),
                    )?;
                    update(aps::procedures::table.find((tenant.namespace(), weighing.id)))
                        .set((
                            aps::procedures::for_each_value_namespace_id.eq(tenant.namespace()),
                            aps::procedures::for_each_value_id.eq(held),
                            aps::procedures::for_each_asset_namespace_id.eq(tenant.namespace()),
                            aps::procedures::for_each_asset_id.eq(sample),
                        ))
                        .execute(connection)?;
                    record_number(connection, &tenant, weighing, weigh.mass, 1, *reading)?;
                }
            }
            let mut decisions = Vec::new();
            for (sample, pass) in samples {
                let done = Outcome::Loop("done", None, None);
                let step = (run, dry_loads);
                let sample = (sample, pass, 1);
                decisions
                    .push(insert_decision(connection, &tenant, step, tubes, sample, done, None)?);
            }
            Ok((run, samples, read, decisions))
        })
        .expect("three loads of one batch");
    for (decision, expected) in decisions.into_iter().zip([
        [11.0, 1200.0, 10.0],
        [12.0, 1200.0, 10.0],
        [13.0, 1200.0, 10.0],
        [14.0, 1500.0, 20.0],
    ]) {
        for (variable, expected) in [dry_mass, speed, duration].into_iter().zip(expected) {
            assert_eq!(
                procedure_decision_frames::table
                    .inner_join(
                        values::table.on(values::id.eq(procedure_decision_frames::value_id))
                    )
                    .filter(procedure_decision_frames::id.eq(decision))
                    .filter(procedure_decision_frames::variable_id.eq(variable))
                    .select(values::float_value)
                    .load::<Option<f64>>(replica.connection())
                    .expect("what a rule reads"),
                [Some(expected)]
            );
        }
    }
    let mut read = |variable: Uuid| {
        let mut readings = frame_values::table
            .filter(frame_values::procedure_id.eq(batch.id))
            .filter(frame_values::variable_id.eq(variable))
            .select((
                frame_values::sample_asset_id.assume_not_null(),
                frame_values::iteration.assume_not_null(),
                frame_values::status_id,
                frame_values::aborted,
                frame_values::source_procedure_id.assume_not_null(),
                frame_values::value_id,
            ))
            .load::<(Uuid, i64, String, bool, Uuid, Uuid)>(replica.connection())
            .expect("readings of the batch")
            .into_iter()
            .map(|(sample, pass, status, aborted, source, value)| {
                let source = Run { id: source, template: batch.template };
                let reading = read_value(&mut replica, &tenant, source, value).float;
                (sample, pass, status, aborted, reading.expect("number"))
            })
            .collect::<Vec<_>>();
        readings.sort_by_key(|(sample, _, _, aborted, _)| {
            (!aborted, samples.iter().position(|(held, _)| held == sample))
        });
        readings
    };
    let expected = |aborted: bool, readings: &[f64]| {
        let status = if aborted { "aborted" } else { "in_progress" };
        samples
            .into_iter()
            .zip(readings)
            .map(|((sample, pass), reading)| (sample, pass, status.to_owned(), aborted, *reading))
            .collect::<Vec<_>>()
    };
    assert_eq!(read(dry_mass), expected(false, &[11.0, 12.0, 13.0, 14.0]));
    for (variable, aborted, standing) in [
        (speed, 900.0, [1200.0, 1200.0, 1200.0, 1500.0]),
        (duration, 5.0, [10.0, 10.0, 10.0, 20.0]),
    ] {
        assert_eq!(
            read(variable),
            [expected(true, &[aborted; 3]), expected(false, &standing)].concat()
        );
    }
}

diesel::table! {
    /// The columns of the view `sample_step_states` the tests read.
    sample_step_states (parent_procedure_id, step_id, asset_id) {
        parent_procedure_id -> rosetta_uuid::diesel_impls::Uuid,
        step_id -> rosetta_uuid::diesel_impls::Uuid,
        asset_id -> rosetta_uuid::diesel_impls::Uuid,
        situation_id -> Text,
        iteration -> BigInt,
    }
}

/// A step over the tubes of a batch, with the variable of its callee that
/// takes them.
#[derive(Clone, Copy)]
struct BatchStep {
    step: Uuid,
    template: Uuid,
    variable: Uuid,
}

/// Where each of `tubes` stands at `step` of `run`, as its situation and pass.
fn situations(
    connection: &mut SqliteConnection,
    (run, step): (Run, Uuid),
    tubes: &[Uuid],
) -> String {
    let states = sample_step_states::table
        .filter(sample_step_states::parent_procedure_id.eq(run.id))
        .filter(sample_step_states::step_id.eq(step))
        .select((
            sample_step_states::asset_id,
            sample_step_states::situation_id,
            sample_step_states::iteration,
        ))
        .load::<(Uuid, String, i64)>(connection)
        .expect("states");
    assert_eq!(states.len(), tubes.len());
    tubes
        .iter()
        .map(|tube| {
            let (_, situation, pass) =
                states.iter().find(|(asset, _, _)| asset == tube).expect("state of a tube");
            format!("{situation}.{pass}")
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// A run that weighs each tube of a batch, dries them in loads of three or
/// four over repeated passes, and reads them on plates of three to five once
/// all are dry.
struct BatchRun {
    /// The mass that weighing a tube may record.
    mass: Uuid,
    replica: Replica,
    tenant: Tenant,
    run: Run,
    batch: Uuid,
    tubes: Vec<Uuid>,
    blanks: [Uuid; 3],
    weigh: BatchStep,
    dry: BatchStep,
    read: BatchStep,
}

impl BatchRun {
    fn new(size: i32) -> Self {
        let (mut replica, tenant, model) = lookup_replica();
        let (mass, run, batch, tubes, blanks, [weigh, dry, read]) = replica
            .deliver(|connection| {
                let weighing = insert_weighing(connection, &tenant, model, "weigh", true)?;
                let parent = insert_template(connection, &tenant, "batch")?;
                let all = insert_asset_variable(connection, &tenant, parent, model, "tubes", true)?;
                let mut callees = vec![(weighing.template, weighing.tube)];
                for (name, maximum, strict) in [("dry", 4, false), ("read", 5, true)] {
                    let template = insert_template(connection, &tenant, name)?;
                    let variable =
                        insert_asset_variable(connection, &tenant, template, model, "held", true)?;
                    update(value_declarations::table.filter(value_declarations::id.eq(variable)))
                        .set((
                            value_declarations::minimum_count.eq(3),
                            value_declarations::maximum_count.eq(maximum),
                            value_declarations::shortfall_fails.eq(strict),
                        ))
                        .execute(connection)?;
                    publish_template(connection, &tenant, template)?;
                    callees.push((template, variable));
                }
                let mut steps = Vec::new();
                for ((template, variable), position) in callees.into_iter().zip(0..) {
                    let bindings = [(variable, all)];
                    let step = insert_call(
                        connection,
                        &tenant,
                        parent,
                        template,
                        position,
                        Some(all),
                        &bindings,
                    )?;
                    if position > 0 {
                        let before: BatchStep = steps[steps.len() - 1];
                        let edge = (before.step, position - 1);
                        insert_edge(connection, &tenant, parent, edge, (step, position))?;
                    }
                    update(
                        procedure_template_steps::table
                            .filter(procedure_template_steps::id.eq(step)),
                    )
                    .set((
                        procedure_template_steps::repeated.eq(position == 1),
                        procedure_template_steps::waits_for_batch.eq(position == 2),
                    ))
                    .execute(connection)?;
                    steps.push(BatchStep { step, template, variable });
                }
                insert_failure_default(connection, &tenant, parent)?;
                publish_template(connection, &tenant, parent)?;
                let run = insert_run(connection, &tenant, parent, None)?;
                let new = new_value(connection, &tenant, parent, all, Reading::default())?;
                let batch = record_value(connection, &tenant, run, all, 1, &new)?;
                let mut tubes = Vec::new();
                for position in 1..=size {
                    let name = format!("tube {position}");
                    let tube = insert_asset(connection, &tenant, model, &name)?;
                    insert_element(connection, &tenant, (run, batch), Some(tube), position)?;
                    tubes.push(tube);
                }
                let mut blanks = [Uuid::new_v4(); 3];
                for (blank, name) in blanks.iter_mut().zip(["blank 1", "blank 2", "blank 3"]) {
                    *blank = insert_asset(connection, &tenant, model, name)?;
                }
                Ok((weighing.mass, run, batch, tubes, blanks, [steps[0], steps[1], steps[2]]))
            })
            .expect("run over a batch");
        Self { mass, replica, tenant, run, batch, tubes, blanks, weigh, dry, read }
    }

    /// Inserts a run of `called` over `asset` alone.
    fn sample(&mut self, called: BatchStep, asset: Option<Uuid>) -> QueryResult<Run> {
        let Self { replica, tenant, run, batch, .. } = self;
        replica.write(|connection| {
            insert_run_over(
                connection,
                tenant,
                called.template,
                Some((*run, called.step)),
                asset.map(|asset| (*batch, asset)),
                1,
                "in_progress",
            )
        })
    }

    /// Inserts a run of `called` that holds `samples`, each a tube with its
    /// pass, and then `added`.
    fn load(
        &mut self,
        called: BatchStep,
        status: &str,
        samples: &[(usize, i64)],
        added: &[Uuid],
    ) -> QueryResult<(Run, Uuid)> {
        let Self { replica, tenant, run, batch, tubes, .. } = self;
        let samples = samples.iter().map(|(tube, pass)| (tubes[*tube], *pass)).collect::<Vec<_>>();
        replica.write(|connection| {
            let caller = Some((*run, called.step));
            let load =
                insert_run_over(connection, tenant, called.template, caller, None, 1, status)?;
            let held =
                record_load(connection, tenant, (load, called.variable), (*run, *batch), &samples)?;
            let assets = samples.iter().map(|(tube, _)| tube).chain(added);
            for (asset, position) in assets.zip(1..) {
                insert_element(connection, tenant, (load, held), Some(*asset), position)?;
            }
            Ok((load, held))
        })
    }

    fn start(&mut self, run: Run) -> QueryResult<usize> {
        let namespace = self.tenant.namespace();
        self.replica.write(|connection| {
            update(aps::procedures::table.find((namespace, run.id)))
                .set((
                    aps::procedures::status_id.eq("in_progress"),
                    aps::procedures::started_at.eq(TimestampUTC::now()),
                ))
                .execute(connection)
        })
    }

    fn abort(&mut self, run: Run) -> QueryResult<usize> {
        self.close(run, "aborted", "The oven lost power.")
    }

    /// Ends `run` as `status`, with `note`.
    fn close(&mut self, run: Run, status: &str, note: &str) -> QueryResult<usize> {
        let namespace = self.tenant.namespace();
        self.replica.write(|connection| {
            update(aps::procedures::table.find((namespace, run.id)))
                .set((
                    aps::procedures::status_id.eq(status),
                    aps::procedures::ended_at.eq(TimestampUTC::now()),
                    aps::procedures::note.eq(note),
                ))
                .execute(connection)
        })
    }

    fn complete(&mut self, run: Run) -> QueryResult<usize> {
        let Self { replica, tenant, .. } = self;
        replica.write(|connection| complete_run(connection, tenant, run))
    }

    fn weigh(&mut self, tubes: impl IntoIterator<Item = usize>) {
        for tube in tubes {
            let weighing = self.sample(self.weigh, Some(self.tubes[tube])).expect("weighing");
            self.complete(weighing).expect("weighed tube");
        }
    }

    /// Delivers a decision for `tube` at `pass`, the outcome of a loop when one
    /// is given and a failure otherwise.
    fn decide(&mut self, called: BatchStep, tube: usize, pass: i64, outcome: Option<&str>) -> Uuid {
        let Self { replica, tenant, run, batch, tubes, .. } = self;
        let step = (*run, called.step);
        let taken = outcome.map_or(Outcome::Failure(true, None, Some("The well leaked.")), |id| {
            Outcome::Loop(id, None, (id == "failed").then_some("The tube broke."))
        });
        replica
            .deliver(|connection| {
                insert_decision(
                    connection,
                    tenant,
                    step,
                    *batch,
                    (tubes[tube], pass, 1),
                    taken,
                    None,
                )
            })
            .expect("decision")
    }

    /// Delivers `user` as the performer of `load`, on another day.
    fn perform_as(&mut self, load: Run, user: Uuid) {
        let Self { replica, tenant, .. } = self;
        let [started, ended] = ["2026-03-01T09:00:00Z", "2026-03-01T17:00:00Z"]
            .map(|instant| instant.parse::<TimestampUTC>().expect("instant"));
        replica
            .deliver(|connection| {
                let run = aps::procedures::table.find((tenant.namespace(), load.id));
                let status = run.select(aps::procedures::status_id).first::<String>(connection)?;
                update(run)
                    .set((
                        aps::procedures::performed_by_id.eq(user),
                        aps::procedures::started_at.eq(started),
                        aps::procedures::ended_at.eq((status != "in_progress").then_some(ended)),
                    ))
                    .execute(connection)
            })
            .expect("performer of a load");
    }

    /// Who performed each of `loads`.
    fn performers(&mut self, loads: &[Run]) -> Vec<Option<Uuid>> {
        let Self { replica, tenant, .. } = self;
        loads
            .iter()
            .map(|load| {
                aps::procedures::table
                    .find((tenant.namespace(), load.id))
                    .select(aps::procedures::performed_by_id)
                    .first(replica.connection())
                    .expect("performer")
            })
            .collect()
    }

    /// Asserts where each tube stands at `called`, as its situation and pass.
    fn assert_states(&mut self, called: BatchStep, expected: &str) {
        let step = (self.run, called.step);
        assert_eq!(situations(self.replica.connection(), step, &self.tubes), expected);
    }
}

/// Rows T149, T168 and T230.
#[test]
fn each_tube_moves_on_as_its_run_completes() {
    let mut batch = BatchRun::new(3);
    let (weigh, dry) = (batch.weigh, batch.dry);
    batch.assert_states(weigh, "S1.1 S1.1 S1.1");
    batch.assert_states(dry, "S0.1 S0.1 S0.1");
    let blank = batch.blanks[0];
    assert_message(
        batch.sample(weigh, Some(blank)).expect_err("asset out of the batch"),
        "new row violates row-level security policy",
    );
    assert_message(
        batch.sample(weigh, None).expect_err("run without a tube"),
        "For each run requires its parent collection element",
    );
    let weighing = batch.sample(weigh, Some(batch.tubes[0])).expect("weighing");
    batch.assert_states(weigh, "S2.1 S1.1 S1.1");
    batch.complete(weighing).expect("weighed tube");
    batch.assert_states(weigh, "S5.1 S1.1 S1.1");
    batch.assert_states(dry, "S1.1 S0.1 S0.1");
}

/// Row T666.
#[test]
fn a_planned_load_changes_nothing_until_it_starts() {
    let mut batch = BatchRun::new(5);
    let dry = batch.dry;
    let (first, _) =
        batch.load(dry, "planned", &[(0, 1), (1, 1), (2, 1)], &[]).expect("first plan");
    let (second, _) =
        batch.load(dry, "planned", &[(0, 1), (3, 1), (4, 1)], &[]).expect("second plan");
    batch.assert_states(dry, "S0.1 S0.1 S0.1 S0.1 S0.1");
    batch.weigh(0..5);
    batch.assert_states(dry, "S1.1 S1.1 S1.1 S1.1 S1.1");
    batch.start(first).expect("first load");
    batch.assert_states(dry, "S2.1 S2.1 S2.1 S1.1 S1.1");
    batch.abort(second).expect("dropped plan");
    batch.assert_states(dry, "S2.1 S2.1 S2.1 S1.1 S1.1");
}

/// Row T666.
#[test]
fn an_end_fails_a_ready_tube_that_a_planned_run_names() {
    let mut day = EndedRun::new();
    day.handle(DRY, 0, "planned").expect("drying planned before the weighing");
    day.assert_states(DRY, "S0.1 S0.1 S0.1 S0.1 S0.1 S0.1 S0.1 S0.1 S0.1");
    let weighing = day.handle(WEIGH, 0, "in_progress").expect("weighing");
    day.close(weighing, "completed", None).expect("weighed tube");
    day.assert_states(DRY, "S1.1 S0.1 S0.1 S0.1 S0.1 S0.1 S0.1 S0.1 S0.1");
    let stop = day.end(day.steps[DRY], "The oven broke.").expect("end of the drying");
    day.end_tube(stop, 0, 1).expect("ended tube");
    day.assert_states(DRY, "S8.1 S0.1 S0.1 S0.1 S0.1 S0.1 S0.1 S0.1 S0.1");
}

/// Rows T153, T154, T155, T156, T158, T166, T168, T170, T239 and T652.
#[test]
fn tubes_of_an_aborted_load_enter_a_new_one() {
    let mut batch = BatchRun::new(7);
    let dry = batch.dry;
    batch.weigh(0..6);
    let (first, _) =
        batch.load(dry, "in_progress", &[(0, 1), (1, 1), (2, 1)], &[]).expect("first load");
    let (user, colleague) = (batch.tenant.user(), Uuid::new_v4());
    batch.replica.deliver(|connection| insert_user(connection, colleague)).expect("colleague");
    batch.perform_as(first, colleague);
    let blank = batch.blanks[0];
    let (second, _) = batch
        .load(dry, "in_progress", &[(3, 1), (4, 1), (5, 1)], &[blank])
        .expect("second load with a blank");
    batch.assert_states(dry, "S2.1 S2.1 S2.1 S2.1 S2.1 S2.1 S0.1");
    assert_eq!(batch.performers(&[first, second]), [Some(colleague), Some(user)]);
    batch.abort(second).expect("aborted load");
    batch.assert_states(dry, "S2.1 S2.1 S2.1 S6.1 S6.1 S6.1 S0.1");
    batch
        .load(dry, "in_progress", &[(5, 1), (3, 1), (4, 1)], &[])
        .expect("new attempt in another order");
    batch.assert_states(dry, "S2.1 S2.1 S2.1 S2.1 S2.1 S2.1 S0.1");
}

/// Rows T159, T162, T163, T167, T169, T195, T241, T272, T448, T449, T649 and
/// T667.
#[test]
fn a_batch_dries_and_is_read() {
    let mut batch = BatchRun::new(7);
    let (dry, read) = (batch.dry, batch.read);
    batch.weigh(0..7);
    let (user, colleague) = (batch.tenant.user(), Uuid::new_v4());
    batch.replica.deliver(|connection| insert_user(connection, colleague)).expect("colleague");
    let mut loads = Vec::new();
    for samples in [&[(0, 1), (1, 1), (2, 1)], &[(3, 1), (4, 1), (5, 1)]] {
        let (load, _) = batch.load(dry, "in_progress", samples, &[]).expect("load");
        batch.complete(load).expect("dried load");
        batch.perform_as(load, colleague);
        loads.push(load);
    }
    batch.assert_states(dry, "S3.1 S3.1 S3.1 S3.1 S3.1 S3.1 S1.1");
    for (tube, outcome) in ["again", "again", "done", "done", "done", "failed"].iter().enumerate() {
        batch.decide(dry, tube, 1, Some(outcome));
    }
    batch.assert_states(dry, "S4.1 S4.1 S5.1 S5.1 S5.1 S8.1 S1.1");
    batch.assert_states(read, "S0.1 S0.1 S1.1 S1.1 S1.1 S0.1 S0.1");
    let blank = batch.blanks[0];
    let (mixed, _) = batch
        .load(dry, "in_progress", &[(0, 2), (6, 1)], &[blank])
        .expect("two passes beside a blank");
    loads.push(mixed);
    assert_eq!(batch.performers(&loads), [Some(colleague), Some(colleague), Some(user)]);
    assert_eq!(
        aps::procedures::table
            .find((batch.tenant.namespace(), mixed.id))
            .select(aps::procedures::iteration)
            .first::<i64>(batch.replica.connection())
            .expect("pass of a load"),
        1
    );
    batch.assert_states(dry, "S2.2 S4.1 S5.1 S5.1 S5.1 S8.1 S2.1");
    batch.complete(mixed).expect("load filled by a blank");
    batch.decide(dry, 0, 2, Some("done"));
    batch.decide(dry, 6, 1, Some("done"));
    batch.decide(dry, 1, 2, None);
    batch.assert_states(dry, "S5.2 S8.1 S5.1 S5.1 S5.1 S8.1 S5.1");
    batch.assert_states(read, "S1.1 S0.1 S1.1 S1.1 S1.1 S0.1 S1.1");
    for samples in [&[(0, 1), (2, 1), (3, 1)][..], &[(4, 1), (6, 1)]] {
        let (plate, _) = batch.load(read, "in_progress", samples, &[blank]).expect("plate");
        batch.complete(plate).expect("read plate");
    }
    batch.assert_states(read, "S5.1 S0.1 S5.1 S5.1 S5.1 S0.1 S5.1");
    batch.complete(batch.run).expect("batch");
}

diesel::table! {
    /// Whether an evaluation changes its decision, as the view
    /// `procedure_decision_flips` tells.
    procedure_decision_flips (id) {
        id -> rosetta_uuid::diesel_impls::Uuid,
        flipped -> Bool,
        by_corrector -> Bool,
    }
}

/// Records `reading` as a later `version` of `variable` in `run`, with the
/// correction that explains it and `flips` its flag.
fn correct_number(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    run: Run,
    variable: Uuid,
    version: i32,
    reading: f64,
    flips: bool,
) -> QueryResult<Uuid> {
    let value = record_number(connection, tenant, run, variable, version, reading)?;
    insert_correction(connection, tenant, run, variable, version, flips)?;
    Ok(value)
}

/// Explains the `version` of `variable` in `run`.
fn insert_correction(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    run: Run,
    variable: Uuid,
    version: i32,
    flips: bool,
) -> QueryResult<usize> {
    let minted = tenant.namespace();
    insert_correction_in(connection, tenant, minted, run, variable, version, flips)
}

/// Explains the `version` of `variable` in `run` with a row in the namespace
/// `minted`.
fn insert_correction_in(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    minted: Uuid,
    run: Run,
    variable: Uuid,
    version: i32,
    flips: bool,
) -> QueryResult<usize> {
    let namespace = tenant.namespace();
    let organization = tenant.organization();
    insert_into(aps::procedure_value_corrections::table)
        .values((
            aps::procedure_value_corrections::namespace_id.eq(minted),
            aps::procedure_value_corrections::id.eq(Uuid::new_v4()),
            aps::procedure_value_corrections::organization_namespace_id
                .eq(organization.namespace_id),
            aps::procedure_value_corrections::organization_id.eq(organization.id),
            aps::procedure_value_corrections::procedure_namespace_id.eq(namespace),
            aps::procedure_value_corrections::procedure_id.eq(run.id),
            aps::procedure_value_corrections::variable_namespace_id.eq(namespace),
            aps::procedure_value_corrections::variable_id.eq(variable),
            aps::procedure_value_corrections::version.eq(version),
            aps::procedure_value_corrections::reason.eq("The balance was read again."),
            aps::procedure_value_corrections::flips_decisions.eq(flips),
        ))
        .execute(connection)
}

/// Evaluates the loop `decision` of the run `deciding` at `step` again on
/// `value` of `read`, as an `outcome` with its reason.
fn evaluate_loop(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    decision: Uuid,
    (deciding, step): (Run, Uuid),
    (read, value): (Run, Uuid),
    outcome: &str,
    reason: Option<&str>,
) -> QueryResult<Uuid> {
    let evaluation = Uuid::new_v4();
    let namespace = tenant.namespace();
    let organization = tenant.organization();
    let value_namespace = values::table
        .filter(values::id.eq(value))
        .select(values::namespace_id)
        .first::<Uuid>(connection)?;
    insert_into(aps::procedure_decision_evaluations::table)
        .values((
            aps::procedure_decision_evaluations::namespace_id.eq(namespace),
            aps::procedure_decision_evaluations::id.eq(evaluation),
            aps::procedure_decision_evaluations::organization_namespace_id
                .eq(organization.namespace_id),
            aps::procedure_decision_evaluations::organization_id.eq(organization.id),
            aps::procedure_decision_evaluations::parent_procedure_namespace_id.eq(namespace),
            aps::procedure_decision_evaluations::parent_procedure_id.eq(deciding.id),
            aps::procedure_decision_evaluations::decision_namespace_id.eq(namespace),
            aps::procedure_decision_evaluations::decision_id.eq(decision),
            aps::procedure_decision_evaluations::step_namespace_id.eq(namespace),
            aps::procedure_decision_evaluations::step_id.eq(step),
            aps::procedure_decision_evaluations::parent_template_namespace_id.eq(namespace),
            aps::procedure_decision_evaluations::parent_template_id.eq(deciding.template),
            aps::procedure_decision_evaluations::value_resource_namespace_id.eq(namespace),
            aps::procedure_decision_evaluations::value_resource_id.eq(read.id),
            aps::procedure_decision_evaluations::value_namespace_id.eq(value_namespace),
            aps::procedure_decision_evaluations::value_id.eq(value),
            aps::procedure_decision_evaluations::outcome_id.eq(outcome),
            aps::procedure_decision_evaluations::reason.eq(reason),
            aps::procedure_decision_evaluations::confirmed_by_id.eq(tenant.user()),
            aps::procedure_decision_evaluations::confirmed_at.eq(TimestampUTC::now()),
        ))
        .execute(connection)?;
    insert_into(aps::procedure_decision_evaluation_inputs::table)
        .values((
            aps::procedure_decision_evaluation_inputs::namespace_id.eq(namespace),
            aps::procedure_decision_evaluation_inputs::id.eq(Uuid::new_v4()),
            aps::procedure_decision_evaluation_inputs::organization_namespace_id
                .eq(organization.namespace_id),
            aps::procedure_decision_evaluation_inputs::organization_id.eq(organization.id),
            aps::procedure_decision_evaluation_inputs::parent_procedure_namespace_id.eq(namespace),
            aps::procedure_decision_evaluation_inputs::parent_procedure_id.eq(deciding.id),
            aps::procedure_decision_evaluation_inputs::evaluation_namespace_id.eq(namespace),
            aps::procedure_decision_evaluation_inputs::evaluation_id.eq(evaluation),
            aps::procedure_decision_evaluation_inputs::read_name.eq("mass"),
            aps::procedure_decision_evaluation_inputs::value_resource_namespace_id.eq(namespace),
            aps::procedure_decision_evaluation_inputs::value_resource_id.eq(read.id),
            aps::procedure_decision_evaluation_inputs::value_namespace_id.eq(value_namespace),
            aps::procedure_decision_evaluation_inputs::value_id.eq(value),
        ))
        .execute(connection)?;
    Ok(evaluation)
}

/// Rows T171, T172, T173, T174, T437 and T439.
#[test]
fn a_correction_states_its_reason_once_per_version() {
    let (mut replica, tenant, _, run, [mass]) = replica_with_run([("number", ValueStorage::Float)]);
    replica
        .write(|connection| record_number(connection, &tenant, run, mass, 1, 12.0))
        .expect("first version");
    assert_message(
        replica
            .write(|connection| record_number(connection, &tenant, run, mass, 1, 13.0))
            .expect_err("second first version"),
        "UNIQUE constraint failed",
    );
    assert_message(
        replica
            .write(|connection| insert_correction(connection, &tenant, run, mass, 1, false))
            .expect_err("correction of the first version"),
        "procedure_value_corrections_version_above_one",
    );
    replica
        .write(|connection| correct_number(connection, &tenant, run, mass, 2, 13.0, false))
        .expect("explained version");
}

/// Rows T177, T178, T437, T439, T450, T451, T452, T453 and T454.
#[test]
fn a_correction_evaluates_again_what_read_its_value() {
    let mut batch = BatchRun::new(3);
    let (weigh, dry, mass) = (batch.weigh, batch.dry, batch.mass);
    let weighing = batch.sample(weigh, Some(batch.tubes[0])).expect("weighing");
    {
        let BatchRun { replica, tenant, .. } = &mut batch;
        replica
            .write(|connection| {
                record_number(connection, tenant, weighing, mass, 1, 50.0)?;
                complete_run(connection, tenant, weighing)
            })
            .expect("weighed tube");
    }
    batch.weigh(1..3);
    let (load, _) = batch.load(dry, "in_progress", &[(0, 1), (1, 1), (2, 1)], &[]).expect("load");
    batch.complete(load).expect("dried load");
    let decision = batch.decide(dry, 0, 1, Some("again"));
    let step = (batch.run, dry.step);
    let (tube, blanks) = (batch.tubes[0], [batch.blanks[0], batch.blanks[1]]);
    let (again, _) =
        batch.load(dry, "in_progress", &[(0, 2)], &blanks).expect("second pass of the tube");
    let BatchRun { replica, tenant, .. } = &mut batch;
    let dry_already = Some("The tube was dry.");
    let mut correct = |version: i32, flips: bool, evaluated: Option<(&str, Option<&str>)>| {
        replica
            .write(|connection| {
                let value =
                    correct_number(connection, tenant, weighing, mass, version, 40.0, flips)?;
                let evaluation = evaluated
                    .map(|(outcome, reason)| {
                        let read = (weighing, value);
                        evaluate_loop(connection, tenant, decision, step, read, outcome, reason)
                    })
                    .transpose()?;
                Ok((value, evaluation))
            })
            .expect("correction")
    };
    let (value, flipped) = correct(2, true, Some(("done", dry_already)));
    let (_, standing) = correct(3, false, Some(("again", None)));
    let (later, _) = correct(4, false, None);
    assert_message(
        replica
            .write(|connection| {
                let read = (weighing, value);
                evaluate_loop(connection, tenant, decision, step, read, "again", None)
            })
            .expect_err("second evaluation for one correction"),
        "UNIQUE constraint failed",
    );
    let confirmed = replica
        .write(|connection| {
            let read = (weighing, later);
            evaluate_loop(connection, tenant, decision, step, read, "done", dry_already)
        })
        .expect("flip confirmed after its correction");
    let mut flips = procedure_decision_flips::table
        .select((
            procedure_decision_flips::id,
            procedure_decision_flips::flipped,
            procedure_decision_flips::by_corrector,
        ))
        .load::<(Uuid, bool, bool)>(replica.connection())
        .expect("evaluations");
    let mut expected = vec![
        (flipped.expect("evaluation"), true, true),
        (standing.expect("evaluation"), false, true),
        (confirmed, true, true),
    ];
    flips.sort();
    expected.sort();
    assert_eq!(flips, expected);
    let confirmations = aps::procedure_decision_evaluations::table
        .select((
            aps::procedure_decision_evaluations::confirmed_by_id,
            aps::procedure_decision_evaluations::confirmed_at,
        ))
        .load::<(Option<Uuid>, TimestampUTC)>(replica.connection())
        .expect("confirmations");
    assert_eq!(confirmations.len(), 3);
    for (person, instant) in confirmations {
        assert_eq!(person, Some(tenant.user()));
        assert!(instant <= TimestampUTC::now());
    }
    assert_eq!(
        aps::procedure_load_samples::table
            .filter(aps::procedure_load_samples::asset_id.eq(tube))
            .filter(aps::procedure_load_samples::iteration.gt(1))
            .select(aps::procedure_load_samples::load_resource_id)
            .load::<Uuid>(replica.connection())
            .expect("work after the decision"),
        [again.id]
    );
    let outcome = aps::procedure_loop_decisions::table
        .filter(aps::procedure_loop_decisions::id.eq(decision))
        .select(aps::procedure_loop_decisions::outcome_id)
        .first::<String>(replica.connection())
        .expect("decision");
    assert_eq!(outcome, "again");
}

/// Row T454.
#[test]
fn a_correction_reaches_a_decision_its_corrector_cannot_read() {
    let mut run = DecisionRun::new();
    let tube = run.tubes[0];
    let mass = run.weigh.mass;
    let (weighing, value) =
        run.perform(0, (run.weigh.template, mass), (0, 1), Some(20.0)).expect("weighing");
    let again = Outcome::Loop("again", Some("again"), None);
    let decision = run.settle(2, (tube, 1, 1), again, None).expect("another pass");
    let read = [Form::Stored(weighing, value.expect("mass"))];
    run.read(decision, "mass", &read).expect("read of the mass");
    let DecisionRun { replica, tenant, .. } = &mut run;
    let colleague = replica
        .deliver(|connection| {
            let colleague = Tenant::insert(connection);
            for shared in [weighing.template, weighing.id] {
                grant_reader(connection, tenant, shared, colleague.user())?;
            }
            Ok(colleague)
        })
        .expect("a colleague who reads the weighing");
    raise_to_writer(replica, weighing.id, colleague.user());
    replica.act_as(Some(colleague.user()));
    let corrected = replica
        .write(|connection| {
            let recorder = Recorder {
                owner: tenant,
                declarer: tenant.namespace(),
                namespace: colleague.namespace(),
                user: Some(colleague.user()),
                installation: None,
            };
            let reading = Reading { float: Some(21.0), ..Reading::default() };
            let new = new_value(connection, tenant, weighing.template, mass, reading)?;
            let corrected = record_by(connection, &recorder, weighing, mass, 2, &new)?;
            let minted = colleague.namespace();
            insert_correction_in(connection, tenant, minted, weighing, mass, 2, false)?;
            Ok(corrected)
        })
        .expect("correction of the weighing");
    assert_eq!(
        aps::procedure_decisions::table
            .count()
            .get_result::<i64>(replica.connection())
            .expect("decisions the colleague reads"),
        0
    );
    assert_eq!(run.flags(), []);
    run.replica.act_as(Some(run.tenant.user()));
    assert_eq!(run.flags(), [(decision, corrected)]);
    let DecisionRun { replica, tenant, run: deciding, steps, .. } = &mut run;
    replica
        .write(|connection| {
            let step = (*deciding, steps[2]);
            let read = (weighing, corrected);
            evaluate_loop(connection, tenant, decision, step, read, "again", None)
        })
        .expect("evaluation by a writer of the deciding run");
    assert_eq!(run.flags(), []);
}

diesel::table! {
    /// What the call of a run instructed for a recorded input, as the view
    /// `instructed_values` tells.
    instructed_values (value_id) {
        value_id -> rosetta_uuid::diesel_impls::Uuid,
        instructed_float -> Nullable<Double>,
        deviates -> Bool,
    }
}

/// Fixes the number `reading` as the argument `variable` of `child` at the
/// `step` of `parent`.
fn insert_fixed_argument(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    (parent, step): (Uuid, Uuid),
    (child, variable): (Uuid, Uuid),
    reading: f64,
) -> QueryResult<usize> {
    let namespace = tenant.namespace();
    let organization = tenant.organization();
    let declared = (namespace, child, namespace, variable);
    let table = TableKind::ProcedureTemplateArgumentValues;
    let value = insert_owned_number(connection, tenant, parent, table, declared, reading)?;
    insert_into(procedure_template_argument_values::table)
        .values((
            procedure_template_argument_values::namespace_id.eq(namespace),
            procedure_template_argument_values::id.eq(value),
            procedure_template_argument_values::organization_namespace_id
                .eq(organization.namespace_id),
            procedure_template_argument_values::organization_id.eq(organization.id),
            procedure_template_argument_values::parent_template_namespace_id.eq(namespace),
            procedure_template_argument_values::parent_template_id.eq(parent),
            procedure_template_argument_values::step_namespace_id.eq(namespace),
            procedure_template_argument_values::step_id.eq(step),
            procedure_template_argument_values::child_template_namespace_id.eq(namespace),
            procedure_template_argument_values::child_template_id.eq(child),
            procedure_template_argument_values::child_variable_namespace_id.eq(namespace),
            procedure_template_argument_values::child_variable_id.eq(variable),
        ))
        .execute(connection)
}

/// Explains why `value` of `run` lies outside its range.
fn insert_deviation(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    run: Run,
    value: Uuid,
) -> QueryResult<usize> {
    let organization = tenant.organization();
    insert_into(aps::value_deviations::table)
        .values((
            aps::value_deviations::namespace_id.eq(tenant.namespace()),
            aps::value_deviations::id.eq(Uuid::new_v4()),
            aps::value_deviations::organization_namespace_id.eq(organization.namespace_id),
            aps::value_deviations::organization_id.eq(organization.id),
            aps::value_deviations::resource_namespace_id.eq(tenant.namespace()),
            aps::value_deviations::resource_id.eq(run.id),
            aps::value_deviations::value_namespace_id.eq(tenant.namespace()),
            aps::value_deviations::value_id.eq(value),
            aps::value_deviations::reason.eq("The oven was slow to heat."),
        ))
        .execute(connection)
}

/// Rows T55, T175, T179, T180, T181, T182, T183, T184, T185, T186, T437 and
/// T439.
#[test]
fn a_run_compares_its_inputs_with_what_its_call_instructed() {
    let (mut replica, tenant, _) = lookup_replica();
    let (caller, planned, dry_mass, [fixed, bound, open], [amount, loose, mass]) = replica
        .deliver(|connection| {
            let child = insert_template(connection, &tenant, "dry")?;
            let amount = insert_required_number(connection, &tenant, child, "amount", "input")?;
            let loose = insert_required_number(connection, &tenant, child, "loose", "input")?;
            for (variable, enforcement) in [(amount, "strict"), (loose, "guideline")] {
                set_optional_value(connection, &tenant, child, variable, false, Some(5.0))?;
                update(value_declarations::table.filter(value_declarations::id.eq(variable)))
                    .set((
                        value_declarations::range_enforcement_id.eq(enforcement),
                        value_declarations::tolerance_percentage.eq(10.0),
                    ))
                    .execute(connection)?;
            }
            let mass =
                insert_number_variable(connection, &tenant, child, "mass", "output", MILLIGRAMS)?;
            publish_template(connection, &tenant, child)?;
            let parent = insert_template(connection, &tenant, "plan")?;
            let planned = insert_required_number(connection, &tenant, parent, "planned", "input")?;
            let dry_mass =
                insert_number_variable(connection, &tenant, parent, "dry", "local", MILLIGRAMS)?;
            let mut steps = Vec::new();
            for (position, bindings) in
                [&[][..], &[(amount, planned), (mass, dry_mass)], &[]].into_iter().enumerate()
            {
                let position = i32::try_from(position).expect("position");
                steps.push(insert_call(
                    connection, &tenant, parent, child, position, None, bindings,
                )?);
            }
            insert_fixed_argument(connection, &tenant, (parent, steps[0]), (child, amount), 20.0)?;
            insert_failure_default(connection, &tenant, parent)?;
            publish_template(connection, &tenant, parent)?;
            let caller = insert_run(connection, &tenant, parent, None)?;
            record_number(connection, &tenant, caller, planned, 1, 30.0)?;
            let mut runs = Vec::new();
            for step in steps {
                runs.push(insert_run(connection, &tenant, child, Some((caller, step)))?);
            }
            Ok((caller, planned, dry_mass, [runs[0], runs[1], runs[2]], [amount, loose, mass]))
        })
        .expect("three runs of one plan");
    let [within, confirmed, defaulted] =
        [(fixed, 21.0), (bound, 30.0), (open, 5.0)].map(|(run, reading)| {
            replica
                .write(|connection| record_number(connection, &tenant, run, amount, 1, reading))
                .expect("reading")
        });
    let told = |replica: &mut Replica, value: Uuid| {
        instructed_values::table
            .filter(instructed_values::value_id.eq(value))
            .select((instructed_values::instructed_float, instructed_values::deviates))
            .first::<(Option<f64>, bool)>(replica.connection())
            .expect("instruction")
    };
    assert_eq!(told(&mut replica, within), (Some(20.0), false));
    assert_eq!(told(&mut replica, confirmed), (Some(30.0), false));
    assert_eq!(told(&mut replica, defaulted), (Some(5.0), false));
    let beyond = replica
        .write(|connection| {
            record_number(connection, &tenant, bound, mass, 1, 11.0)?;
            correct_number(connection, &tenant, bound, mass, 2, 12.0, false)?;
            correct_number(connection, &tenant, caller, planned, 2, 40.0, false)?;
            correct_number(connection, &tenant, fixed, amount, 2, 23.0, false)
        })
        .expect("corrections");
    assert_eq!(told(&mut replica, beyond), (Some(20.0), true));
    assert_eq!(told(&mut replica, confirmed), (Some(40.0), true));
    let mut shared = frame_values::table
        .inner_join(values::table.on(values::id.eq(frame_values::value_id)))
        .filter(frame_values::procedure_id.eq(caller.id))
        .filter(frame_values::variable_id.eq(dry_mass))
        .select(values::float_value.assume_not_null())
        .load::<f64>(replica.connection())
        .expect("versions the caller reads");
    shared.sort_by(f64::total_cmp);
    assert_eq!(shared, [11.0, 12.0]);
    let strict = replica
        .write(|connection| {
            record_number(connection, &tenant, open, loose, 1, 500.0)?;
            correct_number(connection, &tenant, open, amount, 2, 500.0, false)
        })
        .expect("readings out of their range in an open run");
    replica
        .write(|connection| {
            insert_deviation(connection, &tenant, open, strict)?;
            complete_run(connection, &tenant, open)
        })
        .expect("explained reading");
    replica
        .write(|connection| correct_number(connection, &tenant, open, amount, 3, 50.0, false))
        .expect("correction back into the range");
}

diesel::table! {
    /// Each asset with an asset it was made from, as the view `asset_sources`
    /// lists them.
    asset_sources (asset_id, source_asset_id) {
        asset_id -> rosetta_uuid::diesel_impls::Uuid,
        source_asset_id -> rosetta_uuid::diesel_impls::Uuid,
        procedure_id -> rosetta_uuid::diesel_impls::Uuid,
    }
}

/// Names `asset` as the asset of `value`, which `run` holds.
fn name_asset(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    run: Run,
    value: Uuid,
    asset: Uuid,
) -> QueryResult<usize> {
    let namespace = tenant.namespace();
    update(values::table.find((namespace, run.id, namespace, value)))
        .set((values::bound_asset_namespace_id.eq(namespace), values::bound_asset_id.eq(asset)))
        .execute(connection)
}

/// Lists `asset` at `position` of the collection `value` of `run`.
fn insert_element(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    collection: (Run, Uuid),
    asset: Option<Uuid>,
    position: i32,
) -> QueryResult<usize> {
    insert_element_in(connection, tenant, tenant.namespace(), collection, asset, position)
}

/// Lists `asset` at `position` of the collection `value` of `run` with a row in
/// the namespace `minted`.
fn insert_element_in(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    minted: Uuid,
    (run, value): (Run, Uuid),
    asset: Option<Uuid>,
    position: i32,
) -> QueryResult<usize> {
    let namespace = tenant.namespace();
    let organization = tenant.organization();
    insert_into(aps::asset_collection_elements::table)
        .values((
            aps::asset_collection_elements::namespace_id.eq(minted),
            aps::asset_collection_elements::id.eq(Uuid::new_v4()),
            aps::asset_collection_elements::organization_namespace_id.eq(organization.namespace_id),
            aps::asset_collection_elements::organization_id.eq(organization.id),
            aps::asset_collection_elements::collection_namespace_id.eq(namespace),
            aps::asset_collection_elements::collection_id.eq(value),
            aps::asset_collection_elements::collection_resource_namespace_id.eq(namespace),
            aps::asset_collection_elements::collection_resource_id.eq(run.id),
            asset.map(|_| aps::asset_collection_elements::asset_namespace_id.eq(namespace)),
            asset.map(|asset| aps::asset_collection_elements::asset_id.eq(asset)),
            aps::asset_collection_elements::position.eq(position),
        ))
        .execute(connection)
}

/// Rows T127 and T129.
#[test]
fn a_device_names_the_asset_of_a_value_known_by_its_model() {
    let (mut replica, tenant, model, run, [tube]) =
        replica_with_run([("asset", ValueStorage::Asset)]);
    let namespace = tenant.namespace();
    let asset = replica
        .deliver(|connection| insert_asset(connection, &tenant, model, "tube 1"))
        .expect("asset");
    let value = replica
        .write(|connection| {
            let reading = Reading { model: Some(model), ..Reading::default() };
            let new = new_value(connection, &tenant, run.template, tube, reading)?;
            record_value(connection, &tenant, run, tube, 1, &new)
        })
        .expect("tube known by its model");
    let held = |replica: &mut Replica| {
        values::table
            .find((namespace, run.id, namespace, value))
            .select(values::bound_asset_id)
            .first::<Option<Uuid>>(replica.connection())
            .expect("recorded value")
    };
    assert_eq!(held(&mut replica), None);
    assert_message(
        replica
            .write(|connection| name_asset(connection, &tenant, run, value, Uuid::new_v4()))
            .expect_err("asset the device does not hold"),
        "new row violates row-level security policy",
    );
    replica
        .write(|connection| name_asset(connection, &tenant, run, value, asset))
        .expect("asset of the tube");
    assert_eq!(held(&mut replica), Some(asset));
    let versions = procedure_values::table
        .filter(procedure_values::procedure_id.eq(run.id))
        .count()
        .get_result::<i64>(replica.connection())
        .expect("versions");
    assert_eq!(versions, 1);
}

/// Row T129.
#[test]
fn naming_an_asset_flags_no_decision_that_read_it() {
    let mut run = DecisionRun::new();
    let Weighing { template, tube: held, mass } = run.weigh;
    let (tube, hand) = (run.tubes[0], run.hand.template);
    let DecisionRun { replica, tenant, .. } = &mut run;
    let (weighing, unnamed, weighed) = replica
        .write(|connection| {
            let model = assets::table
                .filter(assets::id.eq(tube))
                .select(assets::model_id)
                .first::<Uuid>(connection)?;
            let weighing = insert_run(connection, tenant, template, None)?;
            let reading = Reading { model: Some(model), ..Reading::default() };
            let new = new_value(connection, tenant, template, held, reading)?;
            let unnamed = record_value(connection, tenant, weighing, held, 1, &new)?;
            let weighed = record_number(connection, tenant, weighing, mass, 1, 20.0)?;
            Ok((weighing, unnamed, weighed))
        })
        .expect("weighing of a tube known by its model");
    let choice = Outcome::Branch(hand, Some(hand));
    let decision = run.settle(1, (tube, 1, 1), choice, None).expect("choice");
    for (name, value) in [("tube", unnamed), ("mass", weighed)] {
        run.read(decision, name, &[Form::Stored(weighing, value)]).expect("read");
    }
    let DecisionRun { replica, tenant, .. } = &mut run;
    replica
        .write(|connection| name_asset(connection, tenant, weighing, unnamed, tube))
        .expect("asset of the tube");
    assert_eq!(run.flags(), []);
    let DecisionRun { replica, tenant, .. } = &mut run;
    let corrected = replica
        .write(|connection| correct_number(connection, tenant, weighing, mass, 2, 21.0, false))
        .expect("corrected mass");
    assert_eq!(run.flags(), [(decision, corrected)]);
}

/// Rows T94, T137, T138, T139, T140, T141 and T437.
#[test]
fn a_collection_starts_empty_and_lists_each_asset_once() {
    let (mut replica, tenant, model) = lookup_replica();
    let (run, tubes, [first, second, narrow]) = replica
        .deliver(|connection| {
            let template = insert_template(connection, &tenant, "batch")?;
            let tubes = insert_asset_variable(connection, &tenant, template, model, "tubes", true)?;
            publish_template(connection, &tenant, template)?;
            let first = insert_asset(connection, &tenant, model, "tube 1")?;
            let second = insert_asset(connection, &tenant, model, "tube 2")?;
            let descendant = insert_model(connection, &tenant, "narrow tube", Some(model))?;
            let narrow = insert_asset(connection, &tenant, descendant, "narrow tube 1")?;
            let run = insert_run(connection, &tenant, template, None)?;
            Ok((run, tubes, [first, second, narrow]))
        })
        .expect("run of a batch");
    let record = |replica: &mut Replica, model: Option<Uuid>| {
        replica.write(|connection| {
            let reading = Reading { model, ..Reading::default() };
            let new = new_value(connection, &tenant, run.template, tubes, reading)?;
            record_value(connection, &tenant, run, tubes, 1, &new)
        })
    };
    assert_message(
        record(&mut replica, Some(model)).expect_err("collection with a payload"),
        "values_exact_storage",
    );
    let batch = record(&mut replica, None).expect("empty batch");
    let mut list = |asset, position| {
        replica
            .write(|connection| insert_element(connection, &tenant, (run, batch), asset, position))
    };
    list(Some(first), 1).expect("first tube");
    list(Some(second), 2).expect("second tube");
    for (asset, position) in [(first, 3), (first, 2)] {
        let error = list(Some(asset), position).expect_err("a tube or a position listed twice");
        assert!(
            matches!(error, Error::DatabaseError(DatabaseErrorKind::UniqueViolation, _)),
            "{error}"
        );
    }
    list(Some(narrow), 3).expect("tube of a model below that of the collection");
    list(None, 4).expect_err("element without an asset");
    // The policy refuses a client first, so a delivery reaches the constraint.
    assert_message(
        replica
            .deliver(|connection| insert_element(connection, &tenant, (run, batch), None, 4))
            .expect_err("delivered element without an asset"),
        "NOT NULL constraint failed",
    );
}

/// Adds the local variable `name` holding assets of `model` as `role`.
fn insert_held_variable(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    template: Uuid,
    model: Uuid,
    (name, role, collection): (&str, &str, bool),
) -> QueryResult<Uuid> {
    let variable = insert_asset_variable(connection, tenant, template, model, name, collection)?;
    let namespace = tenant.namespace();
    update(value_declarations::table.find((namespace, template, namespace, variable)))
        .set(value_declarations::role_id.eq(role))
        .execute(connection)?;
    set_direction(connection, tenant, template, variable, "local")?;
    Ok(variable)
}

/// Records `asset` as the asset `variable` of `run` holds.
fn hold_asset(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    run: Run,
    variable: Uuid,
    (model, asset): (Uuid, Uuid),
) -> QueryResult<Uuid> {
    let reading = Reading { model: Some(model), ..Reading::default() };
    let new = new_value(connection, tenant, run.template, variable, reading)?;
    let value = record_value(connection, tenant, run, variable, 1, &new)?;
    name_asset(connection, tenant, run, value, asset)?;
    Ok(value)
}

/// One run pools two tubes and a dosed salt on a mixer into a lot, and the
/// next run takes that lot.
///
/// Rows T135, T145, T444 and T445.
#[test]
fn a_product_is_traced_to_what_its_run_consumed_or_took() {
    let (mut replica, tenant, model) = lookup_replica();
    let (runs, [tubes, salt, mixer, lot, taken, extract], assets) = replica
        .deliver(|connection| {
            let pool = insert_template(connection, &tenant, "pool the tubes")?;
            let take = insert_template(connection, &tenant, "extract the lot")?;
            let mut variables = [pool; 6];
            for (variable, (template, held)) in variables.iter_mut().zip([
                (pool, ("tubes", "consumed", true)),
                (pool, ("salt", "input", false)),
                (pool, ("mixer", "instrument", false)),
                (pool, ("lot", "produced", false)),
                (take, ("lot", "consumed", false)),
                (take, ("extract", "produced", false)),
            ]) {
                *variable = insert_held_variable(connection, &tenant, template, model, held)?;
            }
            let mut assets = [pool; 6];
            for (asset, name) in
                assets.iter_mut().zip(["tube 1", "tube 2", "salt", "mixer", "lot", "extract"])
            {
                *asset = insert_asset(connection, &tenant, model, name)?;
            }
            let mut runs = Vec::new();
            for template in [pool, take] {
                publish_template(connection, &tenant, template)?;
                runs.push(insert_run(connection, &tenant, template, None)?);
            }
            Ok((runs, variables, assets))
        })
        .expect("two runs");
    let [tube_1, tube_2, salt_1, mixer_1, lot_1, extract_1] = assets;
    replica
        .write(|connection| {
            let new = new_value(connection, &tenant, runs[0].template, tubes, Reading::default())?;
            let batch = record_value(connection, &tenant, runs[0], tubes, 1, &new)?;
            for (position, tube) in [(1, tube_1), (2, tube_2)] {
                insert_element(connection, &tenant, (runs[0], batch), Some(tube), position)?;
            }
            for (run, variable, asset) in [
                (runs[0], salt, salt_1),
                (runs[0], mixer, mixer_1),
                (runs[0], lot, lot_1),
                (runs[1], taken, lot_1),
                (runs[1], extract, extract_1),
            ] {
                hold_asset(connection, &tenant, run, variable, (model, asset))?;
            }
            Ok(())
        })
        .expect("a lot and its extract");
    let sources = |replica: &mut Replica, product: Uuid| {
        asset_sources::table
            .filter(asset_sources::asset_id.eq(product))
            .select(asset_sources::source_asset_id)
            .load::<Uuid>(replica.connection())
            .expect("sources")
            .into_iter()
            .collect::<HashSet<_>>()
    };
    assert_eq!(sources(&mut replica, lot_1), HashSet::from([tube_1, tube_2, salt_1]));
    assert_eq!(sources(&mut replica, extract_1), HashSet::from([lot_1]));
    replica
        .deliver(|connection| {
            update(aps::procedures::table.find((tenant.namespace(), runs[1].id)))
                .set((
                    aps::procedures::status_id.eq("aborted"),
                    aps::procedures::ended_at.eq(TimestampUTC::now()),
                    aps::procedures::note.eq("The extract was spilled."),
                ))
                .execute(connection)
        })
        .expect("aborted run");
    assert_eq!(sources(&mut replica, extract_1), HashSet::new());
}

diesel::table! {
    /// The decisions a later value puts in question, as the view
    /// `procedure_decision_flags` tells.
    procedure_decision_flags (decision_id, value_id) {
        decision_id -> rosetta_uuid::diesel_impls::Uuid,
        value_id -> rosetta_uuid::diesel_impls::Uuid,
    }
}

/// A run over four tubes that weighs each, grinds it by one of two
/// alternatives on a rule over `mass`, and dries it in passes on a rule over
/// `moisture`.
struct DecisionRun {
    replica: Replica,
    tenant: Tenant,
    run: Run,
    batch: Uuid,
    tubes: [Uuid; 4],
    weigh: Weighing,
    hand: Weighing,
    mill: Weighing,
    dry: Weighing,
    /// Weighing, grinding and drying.
    steps: [Uuid; 3],
    /// The variables `mass` and `moisture` of the protocol.
    read: [Uuid; 2],
}

/// The outcome of a decision, with what its rule proposed.
#[derive(Clone, Copy)]
enum Outcome<'a> {
    /// Takes a template.
    Branch(Uuid, Option<Uuid>),
    /// Repeats, ends or fails the pass, with a note.
    Loop(&'a str, Option<&'a str>, Option<&'a str>),
    /// Fails or keeps the tube, with a note.
    Failure(bool, Option<bool>, Option<&'a str>),
    /// Skips the step, with a note.
    Skip(Option<&'a str>),
}

/// What a rule read under a name.
#[derive(Clone, Copy)]
enum Form {
    Stored(Run, Uuid),
    Now,
    At(TimestampUTC),
    Unwritten(Uuid),
}

/// Who decides in a run of `tenant`.
struct Decider<'a> {
    tenant: &'a Tenant,
    /// Namespace the decider creates in.
    minted: Uuid,
    user: Option<Uuid>,
    /// Identifier of the deciding installation.
    installation: Option<Uuid>,
}

/// Decides as the tenant on `tube` at `pass` of `step` of `run`, with the
/// reason of an override.
fn insert_decision(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    step: (Run, Uuid),
    batch: Uuid,
    sample: (Uuid, i64, i32),
    outcome: Outcome<'_>,
    reason: Option<&str>,
) -> QueryResult<Uuid> {
    let decider = Decider {
        tenant,
        minted: tenant.namespace(),
        user: Some(tenant.user()),
        installation: None,
    };
    insert_decision_by(connection, &decider, step, batch, sample, outcome, reason)
}

/// Decides as `decider` on `tube` at `pass` of `step` of `run`, with the
/// reason of an override.
fn insert_decision_by(
    connection: &mut SqliteConnection,
    decider: &Decider<'_>,
    (run, step): (Run, Uuid),
    batch: Uuid,
    (tube, pass, attempt): (Uuid, i64, i32),
    outcome: Outcome<'_>,
    reason: Option<&str>,
) -> QueryResult<Uuid> {
    let decision = Uuid::new_v4();
    let minted = decider.minted;
    let namespace = decider.tenant.namespace();
    let organization = decider.tenant.organization();
    insert_into(aps::procedure_decisions::table)
        .values((
            aps::procedure_decisions::namespace_id.eq(minted),
            aps::procedure_decisions::id.eq(decision),
            aps::procedure_decisions::organization_namespace_id.eq(organization.namespace_id),
            aps::procedure_decisions::organization_id.eq(organization.id),
            aps::procedure_decisions::parent_procedure_namespace_id.eq(namespace),
            aps::procedure_decisions::parent_procedure_id.eq(run.id),
            aps::procedure_decisions::parent_template_namespace_id.eq(namespace),
            aps::procedure_decisions::parent_template_id.eq(run.template),
            aps::procedure_decisions::step_namespace_id.eq(namespace),
            aps::procedure_decisions::step_id.eq(step),
            aps::procedure_decisions::iteration.eq(pass),
            aps::procedure_decisions::for_each_value_namespace_id.eq(namespace),
            aps::procedure_decisions::for_each_value_id.eq(batch),
            aps::procedure_decisions::for_each_asset_namespace_id.eq(namespace),
            aps::procedure_decisions::for_each_asset_id.eq(tube),
            aps::procedure_decisions::decision_kind_id.eq(match outcome {
                Outcome::Branch(..) => "branch",
                Outcome::Loop(..) => "loop",
                Outcome::Failure(..) => "failure",
                Outcome::Skip(..) => "skip",
            }),
            aps::procedure_decisions::attempt.eq(attempt),
            aps::procedure_decisions::override_reason.eq(reason),
            aps::procedure_decisions::decided_by_id.eq(decider.user),
            aps::procedure_decisions::decided_by_installation_namespace_id
                .eq(decider.installation.map(|_| namespace)),
            aps::procedure_decisions::decided_by_installation_id.eq(decider.installation),
            aps::procedure_decisions::decided_at.eq(TimestampUTC::now()),
        ))
        .execute(connection)?;
    match outcome {
        Outcome::Branch(chosen, proposed) => {
            insert_into(aps::procedure_branch_decisions::table)
                .values((
                    aps::procedure_branch_decisions::namespace_id.eq(minted),
                    aps::procedure_branch_decisions::id.eq(decision),
                    aps::procedure_branch_decisions::organization_namespace_id
                        .eq(organization.namespace_id),
                    aps::procedure_branch_decisions::organization_id.eq(organization.id),
                    aps::procedure_branch_decisions::parent_procedure_namespace_id.eq(namespace),
                    aps::procedure_branch_decisions::parent_procedure_id.eq(run.id),
                    aps::procedure_branch_decisions::step_namespace_id.eq(namespace),
                    aps::procedure_branch_decisions::step_id.eq(step),
                    aps::procedure_branch_decisions::parent_template_namespace_id.eq(namespace),
                    aps::procedure_branch_decisions::parent_template_id.eq(run.template),
                    aps::procedure_branch_decisions::chosen_template_namespace_id.eq(namespace),
                    aps::procedure_branch_decisions::chosen_template_id.eq(chosen),
                    aps::procedure_branch_decisions::proposed_template_namespace_id
                        .eq(proposed.map(|_| namespace)),
                    aps::procedure_branch_decisions::proposed_template_id.eq(proposed),
                ))
                .execute(connection)
        }
        Outcome::Loop(outcome, proposed, note) => {
            insert_into(aps::procedure_loop_decisions::table)
                .values((
                    aps::procedure_loop_decisions::namespace_id.eq(minted),
                    aps::procedure_loop_decisions::id.eq(decision),
                    aps::procedure_loop_decisions::organization_namespace_id
                        .eq(organization.namespace_id),
                    aps::procedure_loop_decisions::organization_id.eq(organization.id),
                    aps::procedure_loop_decisions::parent_procedure_namespace_id.eq(namespace),
                    aps::procedure_loop_decisions::parent_procedure_id.eq(run.id),
                    aps::procedure_loop_decisions::outcome_id.eq(outcome),
                    aps::procedure_loop_decisions::proposed_outcome_id.eq(proposed),
                    aps::procedure_loop_decisions::note.eq(note),
                ))
                .execute(connection)
        }
        Outcome::Failure(failed, proposed, note) => {
            insert_into(aps::procedure_failure_decisions::table)
                .values((
                    aps::procedure_failure_decisions::namespace_id.eq(minted),
                    aps::procedure_failure_decisions::id.eq(decision),
                    aps::procedure_failure_decisions::organization_namespace_id
                        .eq(organization.namespace_id),
                    aps::procedure_failure_decisions::organization_id.eq(organization.id),
                    aps::procedure_failure_decisions::parent_procedure_namespace_id.eq(namespace),
                    aps::procedure_failure_decisions::parent_procedure_id.eq(run.id),
                    aps::procedure_failure_decisions::failed.eq(failed),
                    aps::procedure_failure_decisions::proposed_failed.eq(proposed),
                    aps::procedure_failure_decisions::note.eq(note),
                ))
                .execute(connection)
        }
        Outcome::Skip(note) => {
            insert_into(aps::procedure_skip_decisions::table)
                .values((
                    aps::procedure_skip_decisions::namespace_id.eq(minted),
                    aps::procedure_skip_decisions::id.eq(decision),
                    aps::procedure_skip_decisions::organization_namespace_id
                        .eq(organization.namespace_id),
                    aps::procedure_skip_decisions::organization_id.eq(organization.id),
                    aps::procedure_skip_decisions::parent_procedure_namespace_id.eq(namespace),
                    aps::procedure_skip_decisions::parent_procedure_id.eq(run.id),
                    aps::procedure_skip_decisions::note.eq(note),
                ))
                .execute(connection)
        }
    }?;
    Ok(decision)
}

/// Records that the rule of `decision` of `run` read `name` in `forms`.
fn insert_decision_input(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    run: Run,
    decision: Uuid,
    name: &str,
    forms: &[Form],
) -> QueryResult<usize> {
    let namespace = tenant.namespace();
    let organization = tenant.organization();
    let stored = forms.iter().find_map(|form| {
        match form {
            Form::Stored(run, value) => Some((run.id, *value)),
            _ => None,
        }
    });
    let unwritten = forms.iter().find_map(|form| {
        match form {
            Form::Unwritten(variable) => Some(*variable),
            _ => None,
        }
    });
    let now = forms.iter().find_map(|form| {
        match form {
            Form::Now => Some(TimestampUTC::now()),
            Form::At(instant) => Some(*instant),
            _ => None,
        }
    });
    insert_into(aps::procedure_decision_inputs::table)
        .values((
            aps::procedure_decision_inputs::namespace_id.eq(namespace),
            aps::procedure_decision_inputs::id.eq(Uuid::new_v4()),
            aps::procedure_decision_inputs::organization_namespace_id.eq(organization.namespace_id),
            aps::procedure_decision_inputs::organization_id.eq(organization.id),
            aps::procedure_decision_inputs::parent_procedure_namespace_id.eq(namespace),
            aps::procedure_decision_inputs::parent_procedure_id.eq(run.id),
            aps::procedure_decision_inputs::decision_namespace_id.eq(namespace),
            aps::procedure_decision_inputs::decision_id.eq(decision),
            aps::procedure_decision_inputs::read_name.eq(name),
            aps::procedure_decision_inputs::value_resource_namespace_id
                .eq(stored.map(|_| namespace)),
            aps::procedure_decision_inputs::value_resource_id
                .eq(stored.map(|(resource, _)| resource)),
            aps::procedure_decision_inputs::value_namespace_id.eq(stored.map(|_| namespace)),
            aps::procedure_decision_inputs::value_id.eq(stored.map(|(_, value)| value)),
            aps::procedure_decision_inputs::now_instant.eq(now),
            aps::procedure_decision_inputs::unwritten_variable_namespace_id
                .eq(unwritten.map(|_| namespace)),
            aps::procedure_decision_inputs::unwritten_variable_id.eq(unwritten),
            aps::procedure_decision_inputs::unwritten_variable_template_namespace_id
                .eq(unwritten.map(|_| namespace)),
            aps::procedure_decision_inputs::unwritten_variable_template_id
                .eq(unwritten.map(|_| run.template)),
        ))
        .execute(connection)
}

impl DecisionRun {
    fn new() -> Self {
        Self::for_kind(CallerKind::Authenticated)
    }

    /// The run on a replica that acts as `kind`.
    fn for_kind(kind: CallerKind) -> Self {
        let (mut replica, tenant, model) = lookup_replica_for(kind);
        let (run, batch, tubes, [weigh, hand, mill, dry], steps, read) = replica
            .deliver(|connection| {
                let weigh = insert_weighing(connection, &tenant, model, "weigh", false)?;
                let hand = insert_weighing(connection, &tenant, model, "grind by hand", true)?;
                let mill = insert_weighing(connection, &tenant, model, "grind by mill", true)?;
                let dry = insert_weighing(connection, &tenant, model, "dry", true)?;
                let parent = insert_template(connection, &tenant, "prepare")?;
                let all = insert_asset_variable(connection, &tenant, parent, model, "tubes", true)?;
                let mass = insert_required_number(connection, &tenant, parent, "mass", "local")?;
                let moisture =
                    insert_required_number(connection, &tenant, parent, "moisture", "local")?;
                set_optional_value(connection, &tenant, parent, moisture, true, None)?;
                let mut steps = Vec::new();
                for ((child, written), position) in
                    [(&weigh, Some(mass)), (&hand, None), (&dry, Some(moisture))]
                        .into_iter()
                        .zip(0..)
                {
                    let bindings = std::iter::once((child.tube, all))
                        .chain(written.map(|variable| (child.mass, variable)))
                        .collect::<Vec<_>>();
                    let step = insert_call(
                        connection,
                        &tenant,
                        parent,
                        child.template,
                        position,
                        Some(all),
                        &bindings,
                    )?;
                    if let Some(before) = steps.last() {
                        let edge = (*before, position - 1);
                        insert_edge(connection, &tenant, parent, edge, (step, position))?;
                    }
                    steps.push(step);
                }
                insert_alternative(connection, &tenant, steps[1], parent, mill.template, 1)?;
                insert_call_binding(
                    connection,
                    &tenant,
                    steps[1],
                    parent,
                    mill.template,
                    (mill.template, mill.tube),
                    (parent, all),
                )?;
                let heavy = insert_rule(connection, &tenant, parent, &["mass"])?;
                set_alternative_rule(connection, &tenant, steps[1], 0, Some(heavy))?;
                let wet = insert_rule(connection, &tenant, parent, &["moisture"])?;
                let late = insert_rule(connection, &tenant, parent, &["now"])?;
                set_failure_rule(connection, &tenant, parent, steps[2], Some(late))?;
                update(
                    procedure_template_steps::table
                        .filter(procedure_template_steps::parent_template_id.eq(parent)),
                )
                .set(procedure_template_steps::waits_for_batch.eq(false))
                .execute(connection)?;
                update(
                    procedure_template_steps::table
                        .filter(procedure_template_steps::id.eq(steps[2])),
                )
                .set((
                    procedure_template_steps::repeated.eq(true),
                    procedure_template_steps::decision_rule_namespace_id.eq(tenant.namespace()),
                    procedure_template_steps::decision_rule_id.eq(wet),
                ))
                .execute(connection)?;
                insert_failure_default(connection, &tenant, parent)?;
                publish_template(connection, &tenant, parent)?;
                let run = insert_run(connection, &tenant, parent, None)?;
                let new = new_value(connection, &tenant, parent, all, Reading::default())?;
                let batch = record_value(connection, &tenant, run, all, 1, &new)?;
                let mut tubes = Vec::new();
                for position in 1..=4 {
                    let name = format!("tube {position}");
                    let tube = insert_asset(connection, &tenant, model, &name)?;
                    insert_element(connection, &tenant, (run, batch), Some(tube), position)?;
                    tubes.push(tube);
                }
                let tubes = [tubes[0], tubes[1], tubes[2], tubes[3]];
                let steps = [steps[0], steps[1], steps[2]];
                Ok((run, batch, tubes, [weigh, hand, mill, dry], steps, [mass, moisture]))
            })
            .expect("protocol with decisions");
        Self { replica, tenant, run, batch, tubes, weigh, hand, mill, dry, steps, read }
    }

    /// Runs `step` as `called` over `tube` at `pass`, completed with `reading`
    /// when one is given. Returns the run and the value it recorded.
    fn perform(
        &mut self,
        step: usize,
        (template, output): (Uuid, Uuid),
        (tube, pass): (usize, i64),
        reading: Option<f64>,
    ) -> QueryResult<(Run, Option<Uuid>)> {
        let Self { replica, tenant, run, batch, tubes, steps, .. } = self;
        replica.write(|connection| {
            let caller = Some((*run, steps[step]));
            let sample = Some((*batch, tubes[tube]));
            let called =
                insert_run_over(connection, tenant, template, caller, sample, pass, "in_progress")?;
            let value = reading
                .map(|reading| record_number(connection, tenant, called, output, 1, reading))
                .transpose()?;
            complete_run(connection, tenant, called)?;
            Ok((called, value))
        })
    }

    /// Decides as the client on `sample`, a tube with its pass and the attempt.
    fn settle(
        &mut self,
        step: usize,
        sample: (Uuid, i64, i32),
        outcome: Outcome<'_>,
        reason: Option<&str>,
    ) -> QueryResult<Uuid> {
        let Self { replica, tenant, run, batch, steps, .. } = self;
        replica.write(|connection| {
            insert_decision(
                connection,
                tenant,
                (*run, steps[step]),
                *batch,
                sample,
                outcome,
                reason,
            )
        })
    }

    /// Records that the rule of `decision` read `name` in `forms`.
    fn read(&mut self, decision: Uuid, name: &str, forms: &[Form]) -> QueryResult<usize> {
        let Self { replica, tenant, run, .. } = self;
        replica.write(|connection| {
            insert_decision_input(connection, tenant, *run, decision, name, forms)
        })
    }

    /// Delivers whether the template lets an installation override at `step`.
    fn set_overridable(&mut self, step: usize, overridable: bool) {
        let step = procedure_template_steps::table
            .filter(procedure_template_steps::id.eq(self.steps[step]));
        self.replica
            .deliver(|connection| {
                update(step)
                    .set(procedure_template_steps::decision_overridable.eq(overridable))
                    .execute(connection)
            })
            .expect("step of the template");
    }

    /// Asserts where each tube stands at `step`, as its situation and pass.
    fn assert_states(&mut self, step: usize, expected: &str) {
        let called = (self.run, self.steps[step]);
        assert_eq!(situations(self.replica.connection(), called, &self.tubes), expected);
    }

    fn flags(&mut self) -> Vec<(Uuid, Uuid)> {
        procedure_decision_flags::table
            .select((procedure_decision_flags::decision_id, procedure_decision_flags::value_id))
            .load(self.replica.connection())
            .expect("flags")
    }
}

/// Rows T7, T188, T189, T190, T192, T194, T196, T200, T230, T437, T443, T455,
/// T457, T458, T459, T460 and T461.
#[test]
fn a_grinding_follows_the_choice_for_its_tube() {
    let mut run = DecisionRun::new();
    let weigh = (run.weigh.template, run.weigh.mass);
    let [hand, mill] = [&run.hand, &run.mill].map(|taken| (taken.template, taken.mass));
    let tubes = run.tubes;
    let (weighing, mass) = run.perform(0, weigh, (0, 1), Some(20.0)).expect("first weighing");
    run.perform(0, weigh, (1, 1), Some(60.0)).expect("second weighing");
    run.settle(0, (tubes[2], 1, 1), Outcome::Skip(Some("The balance broke.")), None)
        .expect("skipped weighing");
    run.set_overridable(1, false);
    let heavy = Outcome::Branch(mill.0, Some(hand.0));
    assert_message(
        run.settle(1, (tubes[0], 1, 1), heavy, None).expect_err("override without a reason"),
        "Decision override requires a reason",
    );
    let light = Outcome::Branch(hand.0, Some(hand.0));
    run.settle(1, (Uuid::new_v4(), 1, 1), light, None).expect_err("tube of no batch");
    for (chosen, proposed) in [(weigh.0, hand.0), (hand.0, weigh.0)] {
        let undeclared = Outcome::Branch(chosen, Some(proposed));
        assert_message(
            run.settle(1, (tubes[0], 1, 1), undeclared, Some("A third way."))
                .expect_err("undeclared callee"),
            REFUSED_ROW,
        );
    }
    assert_message(
        run.settle(1, (tubes[0], 1, 2), light, None).expect_err("second attempt of a choice"),
        "procedure_decisions_attempt_failure_only",
    );
    let first = run.settle(1, (tubes[0], 1, 1), light, None).expect("proposed choice");
    assert_message(
        run.settle(1, (tubes[0], 1, 1), light, None).expect_err("second choice"),
        "UNIQUE constraint failed",
    );
    run.settle(1, (tubes[1], 1, 1), heavy, Some("The tube is hard.")).expect("other choice");
    let unweighed = Outcome::Branch(hand.0, None);
    let by_hand = run
        .settle(1, (tubes[2], 1, 1), unweighed, Some("It was never weighed."))
        .expect("choice without a mass");
    for (tube, taken) in [(0, hand), (1, mill), (2, hand)] {
        run.perform(1, taken, (tube, 1), None).expect("grinding");
    }
    let [variable, _] = run.read;
    let stored = Form::Stored(weighing, mass.expect("mass"));
    for forms in [&[][..], &[stored, Form::Now]] {
        assert_message(
            run.read(first, "mass", forms).expect_err("input without one form"),
            "procedure_decision_inputs_one_form",
        );
    }
    assert_message(
        run.read(first, "mass", &[Form::Stored(weighing, Uuid::new_v4())])
            .expect_err("no such value"),
        REFUSED_ROW,
    );
    run.read(first, "mass", &[stored]).expect("stored input");
    run.read(by_hand, "mass", &[Form::Unwritten(variable)]).expect("unwritten input");
    let DecisionRun { replica, tenant, run: parent, batch, steps, .. } = &mut run;
    replica
        .write(|connection| {
            let caller = Some((*parent, steps[0]));
            let sample = Some((*batch, tubes[3]));
            insert_run_over(connection, tenant, weigh.0, caller, sample, 1, "in_progress")
        })
        .expect("weighing under way");
    let early = run
        .settle(1, (tubes[3], 1, 1), unweighed, Some("The balance is slow."))
        .expect("choice before the mass");
    run.read(early, "mass", &[Form::Unwritten(variable)]).expect("unwritten input");
    assert_eq!(run.flags(), []);
    let DecisionRun { replica, tenant, .. } = &mut run;
    let corrected = replica
        .write(|connection| correct_number(connection, tenant, weighing, weigh.1, 2, 70.0, false))
        .expect("corrected mass");
    assert_eq!(run.flags(), [(first, corrected)]);
}

/// Rows T192, T247 and T443.
#[test]
fn an_installation_overrides_only_where_the_step_allows_it() {
    let mut run = DecisionRun::for_kind(CallerKind::BotInstallation);
    run.set_overridable(1, false);
    run.set_overridable(2, true);
    let (hand, mill, tube) = (run.hand.template, run.mill.template, run.tubes[0]);
    let DecisionRun { replica, tenant, run: parent, batch, steps, .. } = &mut run;
    let (installation, settings) = replica
        .deliver(|connection| {
            let installation = insert_installation(connection, tenant)?;
            let written =
                ["procedure_decisions", "procedure_branch_decisions", "procedure_loop_decisions"];
            let settings = installation_settings(connection, tenant, &installation, &written)?;
            Ok((installation, settings))
        })
        .expect("an installed app");
    replica.set_settings(settings);
    let decider = Decider {
        tenant,
        minted: installation.owned,
        user: None,
        installation: Some(installation.id),
    };
    let mut decide = |step: usize, outcome, reason| {
        replica.write(|connection| {
            let step = (*parent, steps[step]);
            insert_decision_by(connection, &decider, step, *batch, (tube, 1, 1), outcome, reason)
        })
    };
    assert_message(
        decide(1, Outcome::Branch(mill, Some(hand)), Some("The tube is hard."))
            .expect_err("override on a step that allows none"),
        "which the step does not allow",
    );
    decide(1, Outcome::Branch(hand, Some(hand)), None).expect("the proposed choice");
    decide(2, Outcome::Loop("done", Some("again"), None), Some("It is dry."))
        .expect("override on a step that allows it");
}

/// Row T197.
#[test]
fn a_time_rule_tells_a_tube_of_20_minutes_from_one_of_40() {
    let mut run = DecisionRun::new();
    for (tube, instant, failed) in
        [(0, "2026-03-01T09:20:00Z", false), (1, "2026-03-01T09:40:00Z", true)]
    {
        let instant = instant.parse::<TimestampUTC>().expect("instant");
        let sample = (run.tubes[tube], 1, 1);
        let decision = run
            .settle(2, sample, Outcome::Failure(failed, Some(failed), None), None)
            .expect("outcome of the time rule");
        run.read(decision, "now", &[Form::At(instant)]).expect("time of the device");
        assert_eq!(
            aps::procedure_decision_inputs::table
                .filter(aps::procedure_decision_inputs::decision_id.eq(decision))
                .select(aps::procedure_decision_inputs::now_instant)
                .first::<Option<TimestampUTC>>(run.replica.connection())
                .expect("time of a decision"),
            Some(instant)
        );
    }
    run.assert_states(2, "S0.1 S8.1 S0.1 S0.1");
}

/// Row T457.
#[test]
fn an_unwritten_read_stands_for_the_default_of_its_variable() {
    let mut run = DecisionRun::new();
    let dry = (run.dry.template, run.dry.mass);
    let (tube, [_, moisture]) = (run.tubes[0], run.read);
    let DecisionRun { replica, tenant, run: parent, .. } = &mut run;
    replica
        .deliver(|connection| {
            set_optional_value(connection, tenant, parent.template, moisture, true, Some(5.0))
        })
        .expect("default of the moisture");
    let (drying, _) = run.perform(2, dry, (0, 1), None).expect("drying without its moisture");
    let done = Outcome::Loop("done", Some("done"), None);
    let decision = run.settle(2, (tube, 1, 1), done, None).expect("proposal on the default");
    run.read(decision, "moisture", &[Form::Unwritten(moisture)]).expect("unwritten input");
    let unwritten = aps::procedure_decision_inputs::table
        .filter(aps::procedure_decision_inputs::decision_id.eq(decision))
        .select(aps::procedure_decision_inputs::unwritten_variable_id.assume_not_null())
        .first::<Uuid>(run.replica.connection())
        .expect("variable without a value");
    assert_eq!(
        value_declarations::table
            .filter(value_declarations::id.eq(unwritten))
            .select(value_declarations::default_float)
            .first::<Option<f64>>(run.replica.connection())
            .expect("what the rule read"),
        Some(5.0)
    );
    assert_eq!(run.flags(), []);
    let DecisionRun { replica, tenant, .. } = &mut run;
    let late = replica
        .write(|connection| record_number(connection, tenant, drying, dry.1, 1, 9.0))
        .expect("late moisture");
    assert_eq!(run.flags(), [(decision, late)]);
}

/// Row T460.
#[test]
fn a_tube_skips_its_extraction_and_is_weighed() {
    let (mut replica, tenant, model) = lookup_replica();
    let (run, batch, tube, weigh, [extracting, weighing]) = replica
        .deliver(|connection| {
            let extract = insert_template(connection, &tenant, "extract")?;
            let source = insert_asset_variable(connection, &tenant, extract, model, "tube", false)?;
            let held = ("extract", "produced", false);
            let product = insert_held_variable(connection, &tenant, extract, model, held)?;
            set_direction(connection, &tenant, extract, product, "output")?;
            publish_template(connection, &tenant, extract)?;
            let weigh = insert_weighing(connection, &tenant, model, "weigh", true)?;
            let parent = insert_template(connection, &tenant, "extract and weigh")?;
            let all = insert_asset_variable(connection, &tenant, parent, model, "tubes", true)?;
            let extracts = insert_held_variable(connection, &tenant, parent, model, held)?;
            let bindings = [(source, all), (product, extracts)];
            let extracting =
                insert_call(connection, &tenant, parent, extract, 0, Some(all), &bindings)?;
            let bindings = [(weigh.tube, all)];
            let weighing =
                insert_call(connection, &tenant, parent, weigh.template, 1, Some(all), &bindings)?;
            insert_edge(connection, &tenant, parent, (extracting, 0), (weighing, 1))?;
            update(
                procedure_template_steps::table
                    .filter(procedure_template_steps::parent_template_id.eq(parent)),
            )
            .set((
                procedure_template_steps::optional.eq(true),
                procedure_template_steps::waits_for_batch.eq(false),
            ))
            .execute(connection)?;
            insert_failure_default(connection, &tenant, parent)?;
            publish_template(connection, &tenant, parent)?;
            let run = insert_run(connection, &tenant, parent, None)?;
            let new = new_value(connection, &tenant, parent, all, Reading::default())?;
            let batch = record_value(connection, &tenant, run, all, 1, &new)?;
            let tube = insert_asset(connection, &tenant, model, "tube")?;
            insert_element(connection, &tenant, (run, batch), Some(tube), 1)?;
            Ok((run, batch, tube, weigh.template, [extracting, weighing]))
        })
        .expect("protocol with an optional extraction");
    let skipped = Outcome::Skip(Some("The solvent ran out."));
    replica
        .write(|connection| {
            let step = (run, extracting);
            insert_decision(connection, &tenant, step, batch, (tube, 1, 1), skipped, None)
        })
        .expect("skipped extraction");
    assert_eq!(situations(replica.connection(), (run, extracting), &[tube]), "S7.1");
    assert_eq!(situations(replica.connection(), (run, weighing), &[tube]), "S1.1");
    replica
        .write(|connection| {
            let (caller, sample) = (Some((run, weighing)), Some((batch, tube)));
            let weighed =
                insert_run_over(connection, &tenant, weigh, caller, sample, 1, "in_progress")?;
            complete_run(connection, &tenant, weighed)
        })
        .expect("weighing of the tube itself");
    assert_eq!(situations(replica.connection(), (run, weighing), &[tube]), "S5.1");
}

/// Row T645.
#[test]
fn a_failed_run_keeps_its_readings_and_no_rule_reads_them() {
    let mut run = DecisionRun::new();
    let dry = run.dry.template;
    let (tube, [_, moisture]) = (run.tubes[0], run.read);
    let output = run.dry.mass;
    let DecisionRun { replica, tenant, run: parent, batch, steps, .. } = &mut run;
    let (drying, reading) = replica
        .write(|connection| {
            let caller = Some((*parent, steps[2]));
            let sample = Some((*batch, tube));
            let drying =
                insert_run_over(connection, tenant, dry, caller, sample, 1, "in_progress")?;
            let reading = record_number(connection, tenant, drying, output, 1, 12.0)?;
            update(aps::procedures::table.find((tenant.namespace(), drying.id)))
                .set((
                    aps::procedures::status_id.eq("failed"),
                    aps::procedures::ended_at.eq(TimestampUTC::now()),
                    aps::procedures::note.eq("The oven broke."),
                ))
                .execute(connection)?;
            Ok((drying, reading))
        })
        .expect("failed drying");
    assert_eq!(read_value(replica, tenant, drying, reading).float, Some(12.0));
    run.assert_states(2, "S6.1 S0.1 S0.1 S0.1");
    let lost = Outcome::Failure(true, None, Some("The tube broke."));
    let decision = run.settle(2, (tube, 1, 1), lost, None).expect("failure by hand");
    assert_eq!(
        procedure_decision_frames::table
            .filter(procedure_decision_frames::id.eq(decision))
            .filter(procedure_decision_frames::variable_id.eq(moisture))
            .count()
            .get_result::<i64>(run.replica.connection())
            .expect("what a rule reads"),
        0
    );
}

/// Rows T191, T193, T194, T197, T198, T199, T247, T455, T458, T459, T461 and
/// T462.
#[test]
fn a_tube_dries_again_ends_or_fails() {
    let mut run = DecisionRun::new();
    let weigh = (run.weigh.template, run.weigh.mass);
    let hand = (run.hand.template, run.hand.mass);
    let dry = (run.dry.template, run.dry.mass);
    let tubes = run.tubes;
    for (tube, asset) in tubes.iter().enumerate() {
        run.perform(0, weigh, (tube, 1), Some(20.0)).expect("weighing");
        let choice = Outcome::Branch(hand.0, Some(hand.0));
        run.settle(1, (*asset, 1, 1), choice, None).expect("choice");
        run.perform(1, hand, (tube, 1), None).expect("grinding");
    }
    let broken = Some("The tube broke.");
    let declined = Outcome::Failure(false, Some(true), None);
    for (attempt, outcome, reason, refusal) in [
        (1, declined, None, "Decision override requires a reason"),
        (1, Outcome::Failure(true, None, None), None, "procedure_failure_decisions_manual_note"),
        (
            2,
            Outcome::Failure(true, None, broken),
            None,
            "Failure attempt follows no previous attempt",
        ),
        (2, Outcome::Skip(None), None, "procedure_decisions_attempt_failure_only"),
        (
            2,
            Outcome::Loop("done", Some("done"), None),
            None,
            "procedure_decisions_attempt_failure_only",
        ),
    ] {
        let refused = run.settle(2, (tubes[3], 1, attempt), outcome, reason).expect_err(refusal);
        assert_message(refused, refusal);
    }
    let kept =
        run.settle(2, (tubes[3], 1, 1), declined, Some("It was kept cold.")).expect("declined");
    run.read(kept, "now", &[Form::Now]).expect("time of the device");
    run.assert_states(2, "S1.1 S1.1 S1.1 S1.1");
    run.settle(2, (tubes[3], 1, 2), Outcome::Failure(true, None, broken), None).expect("by hand");
    run.assert_states(2, "S1.1 S1.1 S1.1 S8.1");
    for tube in 0..3 {
        run.perform(2, dry, (tube, 1), Some(12.0)).expect("drying");
    }
    for (outcome, reason, refusal) in [
        (Outcome::Loop("done", Some("again"), None), None, "Decision override requires a reason"),
        (
            Outcome::Loop("failed", Some("again"), None),
            Some("It burnt."),
            "procedure_loop_decisions_failed_note",
        ),
    ] {
        let refused = run.settle(2, (tubes[0], 1, 1), outcome, reason).expect_err(refusal);
        assert_message(refused, refusal);
    }
    let again = Outcome::Loop("again", Some("again"), None);
    run.settle(2, (tubes[0], 1, 1), again, None).expect("another pass");
    let done = Outcome::Loop("done", Some("again"), None);
    run.settle(2, (tubes[1], 1, 1), done, Some("It is dry.")).expect("last pass");
    let burnt = Outcome::Loop("failed", Some("again"), Some("It burnt."));
    run.settle(2, (tubes[2], 1, 1), burnt, Some("Nothing is left.")).expect("failed pass");
    let (second, _) = run.perform(2, dry, (0, 2), None).expect("second pass");
    let [_, moisture] = run.read;
    let unread = Outcome::Loop("done", None, None);
    let by_hand = run
        .settle(2, (tubes[0], 2, 1), unread, Some("It feels dry."))
        .expect("pass without its moisture");
    run.read(by_hand, "moisture", &[Form::Unwritten(moisture)]).expect("unwritten input");
    assert_eq!(run.flags(), []);
    let DecisionRun { replica, tenant, .. } = &mut run;
    let late = replica
        .write(|connection| record_number(connection, tenant, second, dry.1, 1, 9.0))
        .expect("late moisture");
    assert_eq!(run.flags(), [(by_hand, late)]);
}

diesel::table! {
    /// What the rules of a decision read, as the view
    /// `procedure_decision_frames` tells.
    procedure_decision_frames (id, variable_id, value_id) {
        id -> rosetta_uuid::diesel_impls::Uuid,
        variable_id -> rosetta_uuid::diesel_impls::Uuid,
        value_id -> rosetta_uuid::diesel_impls::Uuid,
    }
}

allow_tables_to_appear_in_same_query!(procedure_decision_frames, values);

/// Rows T33, T55, T56, T57, T58, T238, T422, T441, T668 and T669.
#[test]
fn rules_and_calls_read_the_pass_before() {
    let (mut replica, tenant, model) = lookup_replica();
    let (dry, [before, speed], [mass, previous], run, batch, tubes, steps, (store, kept)) = replica
        .deliver(|connection| {
            let template = insert_template(connection, &tenant, "dry")?;
            let tube = insert_asset_variable(connection, &tenant, template, model, "tube", false)?;
            let mass = insert_required_number(connection, &tenant, template, "mass", "output")?;
            let before = insert_required_number(connection, &tenant, template, "before", "input")?;
            let speed = insert_required_number(connection, &tenant, template, "speed", "input")?;
            for (variable, default) in [(mass, None), (before, Some(7.0))] {
                set_optional_value(connection, &tenant, template, variable, true, default)?;
            }
            publish_template(connection, &tenant, template)?;
            let dry = Weighing { template, tube, mass };
            let store = insert_template(connection, &tenant, "store")?;
            let stored = insert_asset_variable(connection, &tenant, store, model, "tube", false)?;
            let kept = insert_required_number(connection, &tenant, store, "before", "input")?;
            set_optional_value(connection, &tenant, store, kept, true, None)?;
            publish_template(connection, &tenant, store)?;
            let parent = insert_template(connection, &tenant, "dry to a stable mass")?;
            let all = insert_asset_variable(connection, &tenant, parent, model, "tubes", true)?;
            let mut read = Vec::new();
            for name in ["mass", "previous"] {
                let variable = insert_required_number(connection, &tenant, parent, name, "local")?;
                set_optional_value(connection, &tenant, parent, variable, true, None)?;
                read.push(variable);
            }
            update(
                procedure_template_variables::table
                    .filter(procedure_template_variables::id.eq(read[1])),
            )
            .set((
                procedure_template_variables::previous_of_variable_namespace_id
                    .eq(tenant.namespace()),
                procedure_template_variables::previous_of_variable_id.eq(read[0]),
            ))
            .execute(connection)?;
            let bindings = [(dry.tube, all), (dry.mass, read[0]), (before, read[1])];
            let drying =
                insert_call(connection, &tenant, parent, dry.template, 0, Some(all), &bindings)?;
            insert_fixed_argument(
                connection,
                &tenant,
                (parent, drying),
                (dry.template, speed),
                20.0,
            )?;
            let bindings = [(stored, all), (kept, read[1])];
            let storing = insert_call(connection, &tenant, parent, store, 1, Some(all), &bindings)?;
            insert_edge(connection, &tenant, parent, (drying, 0), (storing, 1))?;
            let wet = insert_rule(connection, &tenant, parent, &["previous", "mass"])?;
            let light = insert_rule(connection, &tenant, parent, &["mass"])?;
            set_failure_rule(connection, &tenant, parent, storing, Some(light))?;
            update(procedure_template_steps::table.filter(procedure_template_steps::id.eq(drying)))
                .set((
                    procedure_template_steps::repeated.eq(true),
                    procedure_template_steps::decision_rule_namespace_id.eq(tenant.namespace()),
                    procedure_template_steps::decision_rule_id.eq(wet),
                ))
                .execute(connection)?;
            insert_failure_default(connection, &tenant, parent)?;
            publish_template(connection, &tenant, parent)?;
            let run = insert_run(connection, &tenant, parent, None)?;
            let new = new_value(connection, &tenant, parent, all, Reading::default())?;
            let batch = record_value(connection, &tenant, run, all, 1, &new)?;
            let mut tubes = Vec::new();
            for (name, position) in [("first tube", 1), ("second tube", 2)] {
                let tube = insert_asset(connection, &tenant, model, name)?;
                insert_element(connection, &tenant, (run, batch), Some(tube), position)?;
                tubes.push(tube);
            }
            let read = [read[0], read[1]];
            let steps = [drying, storing];
            Ok((dry, [before, speed], read, run, batch, tubes, steps, (store, kept)))
        })
        .expect("protocol with a loop");
    let instruction = |replica: &mut Replica, value: Uuid| {
        instructed_values::table
            .filter(instructed_values::value_id.eq(value))
            .select(instructed_values::instructed_float)
            .first::<Option<f64>>(replica.connection())
            .expect("instructed value")
    };
    let reading = |pass: i64| if pass % 2 == 0 { 40.0 } else { 50.0 + f64::from(pass == 3) };
    let mut dried = Vec::new();
    for (tube, passes) in [(tubes[0], 7), (tubes[1], 2)] {
        let mut masses = Vec::new();
        let mut decisions = Vec::new();
        for pass in 1..=passes {
            let (value, [taken, turned], decision) = replica
                .write(|connection| {
                    let caller = Some((run, steps[0]));
                    let sample = Some((batch, tube));
                    let status = "in_progress";
                    let called = insert_run_over(
                        connection,
                        &tenant,
                        dry.template,
                        caller,
                        sample,
                        pass,
                        status,
                    )?;
                    let value = if pass == 4 {
                        None
                    } else {
                        Some(record_number(
                            connection,
                            &tenant,
                            called,
                            dry.mass,
                            1,
                            reading(pass),
                        )?)
                    };
                    let taken = record_number(connection, &tenant, called, before, 1, 50.0)?;
                    let turned = record_number(connection, &tenant, called, speed, 1, 20.0)?;
                    complete_run(connection, &tenant, called)?;
                    let outcome = if pass == passes { "done" } else { "again" };
                    let decision = insert_decision(
                        connection,
                        &tenant,
                        (run, steps[0]),
                        batch,
                        (tube, pass, 1),
                        Outcome::Loop(outcome, Some(outcome), None),
                        None,
                    )?;
                    Ok((value, [taken, turned], decision))
                })
                .expect("permitted pass");
            let before = if pass == 1 || pass == 5 { 7.0 } else { reading(pass - 1) };
            assert_eq!(instruction(&mut replica, taken), Some(before));
            assert_eq!(instruction(&mut replica, turned), Some(20.0));
            masses.push(value);
            decisions.push(decision);
        }
        let judged = replica
            .write(|connection| {
                insert_decision(
                    connection,
                    &tenant,
                    (run, steps[1]),
                    batch,
                    (tube, 1, 1),
                    Outcome::Failure(false, Some(false), None),
                    None,
                )
            })
            .expect("decision after the loop");
        let taken = replica
            .write(|connection| {
                let caller = Some((run, steps[1]));
                let sample = Some((batch, tube));
                let storing =
                    insert_run_over(connection, &tenant, store, caller, sample, 1, "in_progress")?;
                record_number(connection, &tenant, storing, kept, 1, 50.0)
            })
            .expect("storage after the loop");
        assert_eq!(instruction(&mut replica, taken), Some(reading(passes - 1)));
        dried.push((masses, decisions, judged));
    }
    let mut assert_reads = |decision: Uuid, read: [Option<Uuid>; 2]| {
        let held = procedure_decision_frames::table
            .filter(procedure_decision_frames::id.eq(decision))
            .filter(procedure_decision_frames::variable_id.eq_any([mass, previous]))
            .select((procedure_decision_frames::variable_id, procedure_decision_frames::value_id))
            .load::<(Uuid, Uuid)>(replica.connection())
            .expect("frame of the decision");
        let expected = [mass, previous]
            .into_iter()
            .zip(read)
            .filter_map(|(variable, value)| Some((variable, value?)))
            .collect::<HashSet<_>>();
        assert_eq!(held.len(), expected.len());
        assert_eq!(held.into_iter().collect::<HashSet<_>>(), expected);
    };
    for (masses, decisions, judged) in &dried {
        for (pass, decision) in decisions.iter().enumerate() {
            let before = pass.checked_sub(1).and_then(|before| masses[before]);
            assert_reads(*decision, [masses[pass], before]);
        }
        let last = masses.len() - 1;
        assert_reads(*judged, [masses[last], masses[last - 1]]);
    }
}

/// Binds the variable `taking` of its run to the variable `source` of an
/// earlier run, as the `version` of the binding.
fn bind_value(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    target: (Run, Uuid),
    source: (Run, Uuid),
    version: i32,
) -> QueryResult<usize> {
    let binder = (tenant.namespace(), tenant.user());
    bind_value_as(connection, tenant, binder, target, source, version)
}

/// Binds as the person `user`, whose rows lie in the namespace `minted`.
fn bind_value_as(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    (minted, user): (Uuid, Uuid),
    (run, taking): (Run, Uuid),
    (source_run, source): (Run, Uuid),
    version: i32,
) -> QueryResult<usize> {
    let namespace = tenant.namespace();
    let organization = tenant.organization();
    insert_into(aps::procedure_bound_values::table)
        .values((
            aps::procedure_bound_values::namespace_id.eq(minted),
            aps::procedure_bound_values::id.eq(Uuid::new_v4()),
            aps::procedure_bound_values::organization_namespace_id.eq(organization.namespace_id),
            aps::procedure_bound_values::organization_id.eq(organization.id),
            aps::procedure_bound_values::procedure_namespace_id.eq(namespace),
            aps::procedure_bound_values::procedure_id.eq(run.id),
            aps::procedure_bound_values::procedure_template_namespace_id.eq(namespace),
            aps::procedure_bound_values::procedure_template_id.eq(run.template),
            aps::procedure_bound_values::variable_namespace_id.eq(namespace),
            aps::procedure_bound_values::variable_id.eq(taking),
            aps::procedure_bound_values::source_procedure_namespace_id.eq(namespace),
            aps::procedure_bound_values::source_procedure_id.eq(source_run.id),
            aps::procedure_bound_values::source_procedure_template_namespace_id.eq(namespace),
            aps::procedure_bound_values::source_procedure_template_id.eq(source_run.template),
            aps::procedure_bound_values::source_variable_namespace_id.eq(namespace),
            aps::procedure_bound_values::source_variable_id.eq(source),
            aps::procedure_bound_values::bound_by_id.eq(user),
            aps::procedure_bound_values::bound_at.eq(TimestampUTC::now()),
            aps::procedure_bound_values::version.eq(version),
        ))
        .execute(connection)
}

/// The values `run` reads under `variable`, each with the run it comes from.
fn read_frame(replica: &mut Replica, run: Run, variable: Uuid) -> HashSet<(Uuid, Option<Uuid>)> {
    frame_values::table
        .filter(frame_values::procedure_id.eq(run.id))
        .filter(frame_values::variable_id.eq(variable))
        .select((frame_values::value_id, frame_values::source_procedure_id))
        .load(replica.connection())
        .expect("frame")
        .into_iter()
        .collect()
}

/// Rows T363, T365, T366, T439, T443, T679, T680 and T681.
#[test]
fn a_run_reads_the_value_of_an_earlier_one() {
    let (mut replica, tenant, model) = lookup_replica();
    let (weigh, [limit, tare, all], run, elsewhere, step, batch, tube) = replica
        .deliver(|connection| {
            let weigh = insert_weighing(connection, &tenant, model, "weigh", true)?;
            let parent = insert_template(connection, &tenant, "weigh under a limit")?;
            let all = insert_asset_variable(connection, &tenant, parent, model, "tubes", true)?;
            let limit = insert_required_number(connection, &tenant, parent, "limit", "input")?;
            let tare = insert_required_number(connection, &tenant, parent, "tare", "local")?;
            let bindings = [(weigh.tube, all)];
            let step =
                insert_call(connection, &tenant, parent, weigh.template, 0, Some(all), &bindings)?;
            let light = insert_rule(connection, &tenant, parent, &["limit"])?;
            set_failure_rule(connection, &tenant, parent, step, Some(light))?;
            insert_failure_default(connection, &tenant, parent)?;
            publish_template(connection, &tenant, parent)?;
            let run = insert_run(connection, &tenant, parent, None)?;
            let new = new_value(connection, &tenant, parent, all, Reading::default())?;
            let batch = record_value(connection, &tenant, run, all, 1, &new)?;
            let tube = insert_asset(connection, &tenant, model, "tube")?;
            insert_element(connection, &tenant, (run, batch), Some(tube), 1)?;
            let elsewhere = insert_run(connection, &tenant, parent, None)?;
            record_value(connection, &tenant, elsewhere, all, 1, &new)?;
            Ok((weigh, [limit, tare, all], run, elsewhere, step, batch, tube))
        })
        .expect("protocol with a limit");
    let weigh_at = |replica: &mut Replica, reading: Option<f64>| {
        replica
            .write(|connection| {
                let called = insert_run(connection, &tenant, weigh.template, None)?;
                let sample = Reading { model: Some(model), ..Reading::default() };
                let sample = new_value(connection, &tenant, weigh.template, weigh.tube, sample)?;
                record_value(connection, &tenant, called, weigh.tube, 1, &sample)?;
                let value = reading
                    .map(|reading| {
                        record_number(connection, &tenant, called, weigh.mass, 1, reading)
                    })
                    .transpose()?;
                Ok((called, value))
            })
            .expect("weighing")
    };
    let (first, mass) = weigh_at(&mut replica, Some(20.0));
    let (second, other_mass) = weigh_at(&mut replica, Some(30.0));
    let (empty, _) = weigh_at(&mut replica, None);
    let [mass, other_mass] = [mass, other_mass].map(|value| value.expect("mass"));
    replica
        .write(|connection| {
            complete_run(connection, &tenant, first)?;
            complete_run(connection, &tenant, empty)
        })
        .expect("completed weighings");
    let bind = |replica: &mut Replica, source: (Run, Uuid), version: i32| {
        replica.write(|connection| bind_value(connection, &tenant, (run, limit), source, version))
    };
    let unfinished = "Bound value needs a completed run of another root procedure";
    for (source, version, refusal) in [
        ((second, weigh.mass), 1, unfinished),
        ((empty, weigh.mass), 1, "Bound value source holds no value"),
        ((first, weigh.tube), 1, "Bound value cannot be an asset"),
        ((elsewhere, all), 1, "Bound value cannot be an asset"),
        ((first, weigh.mass), 2, "Version follows no previous version"),
    ] {
        assert_message(bind(&mut replica, source, version).expect_err(refusal), refusal);
    }
    bind(&mut replica, (first, weigh.mass), 1).expect("bound limit");
    assert_eq!(read_frame(&mut replica, run, limit), HashSet::from([(mass, Some(first.id))]));

    let decision = replica
        .write(|connection| {
            let decision = insert_decision(
                connection,
                &tenant,
                (run, step),
                batch,
                (tube, 1, 1),
                Outcome::Failure(false, Some(false), None),
                None,
            )?;
            let read = [Form::Stored(first, mass)];
            insert_decision_input(connection, &tenant, run, decision, "limit", &read)?;
            Ok(decision)
        })
        .expect("decision on the bound limit");
    let flags = |replica: &mut Replica| {
        procedure_decision_flags::table
            .select((procedure_decision_flags::decision_id, procedure_decision_flags::value_id))
            .load::<(Uuid, Uuid)>(replica.connection())
            .expect("flags")
    };
    assert_eq!(flags(&mut replica), []);
    let corrected = replica
        .write(|connection| correct_number(connection, &tenant, first, weigh.mass, 2, 21.0, false))
        .expect("correction in the earlier run");
    assert_eq!(
        read_frame(&mut replica, run, limit),
        HashSet::from([(mass, Some(first.id)), (corrected, Some(first.id))])
    );
    assert_eq!(flags(&mut replica), [(decision, corrected)]);

    let child = replica
        .write(|connection| {
            let (caller, sample) = (Some((run, step)), Some((batch, tube)));
            let child = insert_run_over(
                connection,
                &tenant,
                weigh.template,
                caller,
                sample,
                1,
                "in_progress",
            )?;
            record_number(connection, &tenant, child, weigh.mass, 1, 40.0)?;
            complete_run(connection, &tenant, child)?;
            Ok(child)
        })
        .expect("weighing under the same root");
    assert_message(
        bind(&mut replica, (child, weigh.mass), 2).expect_err("run of the same root"),
        unfinished,
    );
    replica.write(|connection| complete_run(connection, &tenant, second)).expect("second weighing");
    bind(&mut replica, (second, weigh.mass), 2).expect("limit bound again");
    assert_eq!(
        read_frame(&mut replica, run, limit),
        HashSet::from([(other_mass, Some(second.id))])
    );
    assert_eq!(flags(&mut replica), [(decision, other_mass)]);

    let own = replica
        .write(|connection| record_number(connection, &tenant, run, limit, 1, 25.0))
        .expect("own limit");
    assert_eq!(read_frame(&mut replica, run, limit), HashSet::from([(own, Some(run.id))]));
    assert_message(
        bind(&mut replica, (first, weigh.mass), 3).expect_err("binding after the own limit"),
        "Bound variable is not one its run records",
    );
    replica
        .write(|connection| bind_value(connection, &tenant, (run, tare), (second, weigh.mass), 1))
        .expect("bound local");
    assert_eq!(read_frame(&mut replica, run, tare), HashSet::from([(other_mass, Some(second.id))]));
}

/// Rows T490 and T682.
#[test]
fn a_bound_value_is_read_without_its_run() {
    let (mut replica, tenant, model) = lookup_replica();
    let (run, limit, unread, mass) = replica
        .deliver(|connection| {
            let weigh = insert_weighing(connection, &tenant, model, "weigh", false)?;
            let template = insert_template(connection, &tenant, "follow up")?;
            let limit = insert_required_number(connection, &tenant, template, "limit", "input")?;
            publish_template(connection, &tenant, template)?;
            let run = insert_run(connection, &tenant, template, None)?;
            let unread = Run { id: Uuid::new_v4(), template: weigh.template };
            let mass = record_number(connection, &tenant, unread, weigh.mass, 1, 20.0)?;
            bind_value(connection, &tenant, (run, limit), (unread, weigh.mass), 1)?;
            Ok((run, limit, unread, mass))
        })
        .expect("rows a reader of the follow-up receives");
    assert_eq!(read_frame(&mut replica, run, limit), HashSet::from([(mass, Some(unread.id))]));
}

/// Explains why `run` goes without the origin `requirement` asks for, or names
/// the `person` who reads what it hides.
fn insert_origin_deviation(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    run: Run,
    requirement: Uuid,
    (person, reason): (Option<Uuid>, Option<&str>),
) -> QueryResult<usize> {
    let namespace = tenant.namespace();
    let organization = tenant.organization();
    insert_into(aps::procedure_origin_deviations::table)
        .values((
            aps::procedure_origin_deviations::namespace_id.eq(namespace),
            aps::procedure_origin_deviations::id.eq(Uuid::new_v4()),
            aps::procedure_origin_deviations::organization_namespace_id
                .eq(organization.namespace_id),
            aps::procedure_origin_deviations::organization_id.eq(organization.id),
            aps::procedure_origin_deviations::procedure_namespace_id.eq(namespace),
            aps::procedure_origin_deviations::procedure_id.eq(run.id),
            aps::procedure_origin_deviations::requirement_template_namespace_id.eq(namespace),
            aps::procedure_origin_deviations::requirement_template_id.eq(run.template),
            aps::procedure_origin_deviations::requirement_namespace_id.eq(namespace),
            aps::procedure_origin_deviations::requirement_id.eq(requirement),
            aps::procedure_origin_deviations::person_id.eq(person),
            aps::procedure_origin_deviations::reason.eq(reason),
        ))
        .execute(connection)
}

/// How many origin deviations `run` holds.
fn count_answers(replica: &mut Replica, run: Run) -> i64 {
    aps::procedure_origin_deviations::table
        .filter(aps::procedure_origin_deviations::procedure_id.eq(run.id))
        .count()
        .get_result(replica.connection())
        .expect("origin deviations")
}

const MISSED_ORIGIN: &str = "Strict origin requirement needs a reason";
const CHECKED_BY_HAND: (Option<Uuid>, Option<&str>) =
    (None, Some("The label was checked by hand."));

/// Rows T114, T344, T349, T357, T361, T370 and T475.
#[test]
fn a_device_asks_for_the_reason_of_a_missed_origin() {
    let (mut replica, tenant, model) = lookup_replica();
    let (origin, requirement, weighed, weight) = replica
        .deliver(|connection| {
            let origin = insert_origin(connection, &tenant, model)?;
            let requirement =
                insert_requirement(connection, &tenant, weight_requirement(&tenant, &origin))?;
            let condition =
                insert_condition(connection, &tenant, &origin, requirement, "at_least")?;
            for (position, sources) in
                [(1, (Some(origin.weight), None)), (2, (None, Some(origin.corrected)))]
            {
                insert_condition_argument(
                    connection, &tenant, &origin, condition, position, sources,
                )?;
            }
            let floor = insert_condition(connection, &tenant, &origin, requirement, "at_least")?;
            let limit = (None, Some(origin.corrected));
            insert_condition_argument(connection, &tenant, &origin, floor, 1, limit)?;
            let fixed = (&Reading { float: Some(10.0), ..Reading::default() }, None);
            let called = (floor, "at_least");
            insert_fixed_condition_argument(connection, &tenant, &origin, called, 2, fixed)?;
            publish_template(connection, &tenant, origin.required)?;
            publish_template(connection, &tenant, origin.requiring)?;
            let weighed = insert_run(connection, &tenant, origin.required, None)?;
            let weight = record_number(connection, &tenant, weighed, origin.weight, 1, 20.0)?;
            complete_run(connection, &tenant, weighed)?;
            Ok((origin, requirement, weighed, weight))
        })
        .expect("a weighing and a surgery that requires one");
    let mut start = |bound: bool, limit: Option<f64>| {
        replica
            .write(|connection| {
                let run = insert_run(connection, &tenant, origin.requiring, None)?;
                if bound {
                    let source = (weighed, origin.weight);
                    bind_value(connection, &tenant, (run, origin.load), source, 1)?;
                } else {
                    record_number(connection, &tenant, run, origin.load, 1, 20.0)?;
                }
                if let Some(limit) = limit {
                    record_number(connection, &tenant, run, origin.corrected, 1, limit)?;
                }
                Ok(run)
            })
            .expect("surgery")
    };
    let accepted = start(true, Some(15.0));
    let missed = [
        start(false, Some(15.0)),
        start(true, Some(25.0)),
        start(true, Some(5.0)),
        start(true, None),
    ];
    replica
        .write(|connection| complete_run(connection, &tenant, accepted))
        .expect("surgery on a weight heavy enough");
    for run in missed {
        assert_message(
            replica
                .write(|connection| complete_run(connection, &tenant, run))
                .expect_err("surgery without the origin it requires"),
            MISSED_ORIGIN,
        );
        replica
            .write(|connection| {
                insert_origin_deviation(connection, &tenant, run, requirement, CHECKED_BY_HAND)?;
                complete_run(connection, &tenant, run)
            })
            .expect("surgery with a reason");
        let status = aps::procedures::table
            .find((tenant.namespace(), run.id))
            .select(aps::procedures::status_id)
            .first::<String>(replica.connection())
            .expect("status");
        assert_eq!(status, "completed");
    }
    assert_eq!(
        read_frame(&mut replica, accepted, origin.load),
        HashSet::from([(weight, Some(weighed.id))])
    );
}

/// Row T375.
#[test]
fn two_producers_call_the_template_an_input_requires() {
    let (mut replica, tenant, model) = lookup_replica();
    let (origin, weighed) = replica
        .deliver(|connection| {
            let origin = insert_origin(connection, &tenant, model)?;
            insert_requirement(connection, &tenant, weight_requirement(&tenant, &origin))?;
            publish_template(connection, &tenant, origin.required)?;
            publish_template(connection, &tenant, origin.requiring)?;
            let mut weighed = Vec::new();
            for name in ["admit an animal", "follow an animal up"] {
                let producer = insert_template(connection, &tenant, name)?;
                let animal =
                    insert_asset_variable(connection, &tenant, producer, model, "animal", false)?;
                let bindings = [(origin.animal, animal)];
                let called = origin.required;
                let step = insert_call(connection, &tenant, producer, called, 0, None, &bindings)?;
                insert_failure_default(connection, &tenant, producer)?;
                publish_template(connection, &tenant, producer)?;
                let parent = insert_run(connection, &tenant, producer, None)?;
                let weighing = insert_run(connection, &tenant, called, Some((parent, step)))?;
                record_number(connection, &tenant, weighing, origin.weight, 1, 20.0)?;
                complete_run(connection, &tenant, weighing)?;
                complete_run(connection, &tenant, parent)?;
                weighed.push(weighing);
            }
            Ok((origin, weighed))
        })
        .expect("weights of two producers");
    for weighing in weighed {
        replica
            .write(|connection| {
                let run = insert_run(connection, &tenant, origin.requiring, None)?;
                let source = (weighing, origin.weight);
                bind_value(connection, &tenant, (run, origin.load), source, 1)?;
                complete_run(connection, &tenant, run)
            })
            .expect("surgery on the weight of either producer");
    }
}

/// Rows T367 and T368.
#[test]
fn the_last_weighing_is_required_and_every_one_is_forbidden() {
    let (mut replica, tenant, model) = lookup_replica();
    let (origin, requirement, animals) = replica
        .deliver(|connection| {
            let origin = insert_origin(connection, &tenant, model)?;
            let requirement = Requirement {
                input: (origin.patient, "asset"),
                required: (origin.required, origin.animal),
                ..weight_requirement(&tenant, &origin)
            };
            let requirement = insert_requirement(connection, &tenant, requirement)?;
            let condition =
                insert_condition(connection, &tenant, &origin, requirement, "at_least")?;
            let weighed = (Some(origin.weight), None);
            insert_condition_argument(connection, &tenant, &origin, condition, 1, weighed)?;
            let fixed = (&Reading { float: Some(10.0), ..Reading::default() }, None);
            let called = (condition, "at_least");
            insert_fixed_condition_argument(connection, &tenant, &origin, called, 2, fixed)?;
            publish_template(connection, &tenant, origin.required)?;
            publish_template(connection, &tenant, origin.requiring)?;
            let mut animals = Vec::new();
            for (name, weights) in [
                ("lost weight", &[20.0, 5.0][..]),
                ("gained weight", &[5.0, 20.0]),
                ("always light", &[5.0]),
            ] {
                let animal = insert_asset(connection, &tenant, model, name)?;
                for (weight, hours) in weights.iter().zip([2, 1]) {
                    let ended = TimestampUTC::from(
                        *TimestampUTC::now() - std::time::Duration::from_secs(hours * 3600),
                    );
                    let run = insert_run(connection, &tenant, origin.required, None)?;
                    hold_asset(connection, &tenant, run, origin.animal, (model, animal))?;
                    record_number(connection, &tenant, run, origin.weight, 1, *weight)?;
                    update(aps::procedures::table.find((tenant.namespace(), run.id)))
                        .set((
                            aps::procedures::status_id.eq("completed"),
                            aps::procedures::started_at.eq(ended),
                            aps::procedures::ended_at.eq(ended),
                        ))
                        .execute(connection)?;
                }
                animals.push(animal);
            }
            Ok((origin, requirement, animals))
        })
        .expect("three animals weighed before");
    for (presence, admitted) in
        [("required", [false, true, false]), ("forbidden", [false, false, true])]
    {
        replica
            .deliver(|connection| {
                update(
                    procedure_template_origin_requirements::table
                        .filter(procedure_template_origin_requirements::id.eq(requirement)),
                )
                .set(procedure_template_origin_requirements::presence_id.eq(presence))
                .execute(connection)
            })
            .expect("presence of the weighing");
        for (animal, admitted) in animals.iter().zip(admitted) {
            let outcome = replica.write(|connection| {
                let run = insert_run(connection, &tenant, origin.requiring, None)?;
                hold_asset(connection, &tenant, run, origin.patient, (model, *animal))?;
                complete_run(connection, &tenant, run)
            });
            if admitted {
                outcome.expect("animal with an admitted history");
            } else {
                assert_message(outcome.expect_err("animal with a refused history"), MISSED_ORIGIN);
            }
        }
    }
}

/// Rows T343, T362, T371, T478 and T479.
#[test]
fn a_device_compares_the_origin_with_its_run() {
    let (mut replica, tenant, model) = lookup_replica();
    let (origin, requirement, sources, [animal, other], late) = replica
        .deliver(|connection| {
            let origin = insert_origin(connection, &tenant, model)?;
            let mut requirement = weight_requirement(&tenant, &origin);
            requirement.maximum_age = Some(3600);
            let requirement = insert_requirement(connection, &tenant, requirement)?;
            let condition =
                insert_condition(connection, &tenant, &origin, requirement, "same_asset")?;
            for (position, sources) in
                [(1, (Some(origin.animal), None)), (2, (None, Some(origin.patient)))]
            {
                insert_condition_argument(
                    connection, &tenant, &origin, condition, position, sources,
                )?;
            }
            publish_template(connection, &tenant, origin.required)?;
            publish_template(connection, &tenant, origin.requiring)?;
            let animal = insert_asset(connection, &tenant, model, "animal")?;
            let other = insert_asset(connection, &tenant, model, "other animal")?;
            let mut sources = Vec::new();
            for hours in [0, 2] {
                let ended = *TimestampUTC::now() - std::time::Duration::from_secs(hours * 3600);
                let run = insert_run(connection, &tenant, origin.required, None)?;
                hold_asset(connection, &tenant, run, origin.animal, (model, animal))?;
                record_number(connection, &tenant, run, origin.weight, 1, 20.0)?;
                update(aps::procedures::table.find((tenant.namespace(), run.id)))
                    .set((
                        aps::procedures::status_id.eq("completed"),
                        aps::procedures::started_at.eq(TimestampUTC::from(ended)),
                        aps::procedures::ended_at.eq(TimestampUTC::from(ended)),
                    ))
                    .execute(connection)?;
                sources.push(run);
            }
            let late = insert_run(connection, &tenant, origin.requiring, None)?;
            record_number(connection, &tenant, late, origin.load, 1, 20.0)?;
            complete_run(connection, &tenant, late)?;
            Ok((origin, requirement, sources, [animal, other], late))
        })
        .expect("two weighings and a surgery completed elsewhere");
    let mut start = |source: Run, patient: Uuid| {
        replica
            .write(|connection| {
                let run = insert_run(connection, &tenant, origin.requiring, None)?;
                hold_asset(connection, &tenant, run, origin.patient, (model, patient))?;
                bind_value(connection, &tenant, (run, origin.load), (source, origin.weight), 1)?;
                Ok(run)
            })
            .expect("surgery")
    };
    let accepted = start(sources[0], animal);
    let refused = [start(sources[1], animal), start(sources[0], other)];
    replica
        .write(|connection| complete_run(connection, &tenant, accepted))
        .expect("surgery on the animal weighed just before");
    for run in refused {
        assert_message(
            replica
                .write(|connection| complete_run(connection, &tenant, run))
                .expect_err("surgery on an old weight or on another animal"),
            MISSED_ORIGIN,
        );
    }
    replica
        .write(|connection| {
            insert_origin_deviation(connection, &tenant, late, requirement, CHECKED_BY_HAND)
        })
        .expect("reason of a completed run");
    replica
        .deliver(|connection| {
            update(
                procedure_template_origin_requirements::table
                    .filter(procedure_template_origin_requirements::id.eq(requirement)),
            )
            .set(procedure_template_origin_requirements::range_enforcement_id.eq("guideline"))
            .execute(connection)
        })
        .expect("the requirement as a guideline");
    for run in refused {
        replica
            .write(|connection| complete_run(connection, &tenant, run))
            .expect("surgery missing a guideline");
        assert_eq!(count_answers(&mut replica, run), 0);
    }
}

/// Rows T475 and T479.
#[test]
fn a_passed_weight_keeps_its_origin_until_typed_over() {
    let (mut replica, tenant, model) = lookup_replica();
    let (origin, parent, [first, second], [weigh, operate], [animal, other]) = replica
        .deliver(|connection| {
            let origin = insert_origin(connection, &tenant, model)?;
            let requirement =
                insert_requirement(connection, &tenant, weight_requirement(&tenant, &origin))?;
            let condition =
                insert_condition(connection, &tenant, &origin, requirement, "same_asset")?;
            for (position, sources) in
                [(1, (Some(origin.animal), None)), (2, (None, Some(origin.patient)))]
            {
                insert_condition_argument(
                    connection, &tenant, &origin, condition, position, sources,
                )?;
            }
            publish_template(connection, &tenant, origin.required)?;
            publish_template(connection, &tenant, origin.requiring)?;
            let parent = insert_template(connection, &tenant, "weigh and operate")?;
            let mut animal = |name, collection| {
                insert_asset_variable(connection, &tenant, parent, model, name, collection)
            };
            let [first, second] = [animal("weighed", false)?, animal("operated", false)?];
            let all = animal("animals", true)?;
            let weight =
                insert_number_variable(connection, &tenant, parent, "weight", "local", MILLIGRAMS)?;
            let bindings = [(origin.animal, first), (origin.weight, weight)];
            let weigh =
                insert_call(connection, &tenant, parent, origin.required, 0, None, &bindings)?;
            let bindings = [(origin.patient, second), (origin.load, weight), (origin.animals, all)];
            let operate =
                insert_call(connection, &tenant, parent, origin.requiring, 1, None, &bindings)?;
            insert_edge(connection, &tenant, parent, (weigh, 0), (operate, 1))?;
            insert_failure_default(connection, &tenant, parent)?;
            let animal = insert_asset(connection, &tenant, model, "animal")?;
            let other = insert_asset(connection, &tenant, model, "other animal")?;
            Ok((origin, parent, [first, second], [weigh, operate], [animal, other]))
        })
        .expect("draft passing a weight");
    replica
        .write(|connection| publish_template(connection, &tenant, parent))
        .expect("protocol passing two animals");
    for (patient, load, kept) in [(animal, 20.0, true), (animal, 25.0, false), (other, 20.0, false)]
    {
        let surgery = replica
            .write(|connection| {
                let run = insert_run(connection, &tenant, parent, None)?;
                hold_asset(connection, &tenant, run, first, (model, animal))?;
                hold_asset(connection, &tenant, run, second, (model, patient))?;
                let weighing =
                    insert_run(connection, &tenant, origin.required, Some((run, weigh)))?;
                hold_asset(connection, &tenant, weighing, origin.animal, (model, animal))?;
                record_number(connection, &tenant, weighing, origin.weight, 1, 20.0)?;
                complete_run(connection, &tenant, weighing)?;
                let surgery =
                    insert_run(connection, &tenant, origin.requiring, Some((run, operate)))?;
                hold_asset(connection, &tenant, surgery, origin.patient, (model, patient))?;
                record_number(connection, &tenant, surgery, origin.load, 1, load)?;
                Ok(surgery)
            })
            .expect("surgery after its weighing");
        let outcome = replica.write(|connection| complete_run(connection, &tenant, surgery));
        if kept {
            outcome.expect("surgery on the passed weight");
        } else {
            assert_message(outcome.expect_err("another weight or animal"), MISSED_ORIGIN);
        }
    }
}

/// Rows T339, T367, T368, T374 and T445.
#[test]
fn a_device_judges_the_history_of_an_asset() {
    let (mut replica, tenant, model) = lookup_replica();
    let (templates, inputs, assets) = replica
        .deliver(|connection| {
            let irradiate = insert_template(connection, &tenant, "irradiate")?;
            let treated =
                insert_asset_variable(connection, &tenant, irradiate, model, "treated", false)?;
            let extract = insert_template(connection, &tenant, "extract")?;
            let held = [
                ("source", "consumed", false),
                ("product", "produced", false),
                ("tool", "instrument", false),
            ];
            let source = insert_held_variable(connection, &tenant, extract, model, held[0])?;
            let product = insert_held_variable(connection, &tenant, extract, model, held[1])?;
            let tool = insert_held_variable(connection, &tenant, extract, model, held[2])?;
            let mut templates = Vec::new();
            let mut inputs = Vec::new();
            for (name, presence, through_sources) in [
                ("dissect", "required", false),
                ("dissect an extract", "required", true),
                ("culture", "forbidden", false),
                ("culture an extract", "forbidden", true),
            ] {
                let template = insert_template(connection, &tenant, name)?;
                let sample =
                    insert_asset_variable(connection, &tenant, template, model, "sample", false)?;
                let requirement = Requirement {
                    template,
                    input: (sample, "asset"),
                    owner: &tenant,
                    required: (irradiate, treated),
                    presence,
                    through_sources,
                    maximum_age: None,
                    hidden: None,
                };
                insert_requirement(connection, &tenant, requirement)?;
                templates.push(template);
                inputs.push(sample);
            }
            for template in [irradiate, extract].iter().chain(&templates) {
                publish_template(connection, &tenant, *template)?;
            }
            let plain = insert_asset(connection, &tenant, model, "plain tube")?;
            let irradiated = insert_asset(connection, &tenant, model, "irradiated tube")?;
            let extracted = insert_asset(connection, &tenant, model, "extract")?;
            let clean = insert_asset(connection, &tenant, model, "extract of a plain tube")?;
            let run = insert_run(connection, &tenant, irradiate, None)?;
            hold_asset(connection, &tenant, run, treated, (model, irradiated))?;
            complete_run(connection, &tenant, run)?;
            let run = insert_run(connection, &tenant, extract, None)?;
            hold_asset(connection, &tenant, run, source, (model, irradiated))?;
            hold_asset(connection, &tenant, run, product, (model, extracted))?;
            complete_run(connection, &tenant, run)?;
            let run = insert_run(connection, &tenant, extract, None)?;
            hold_asset(connection, &tenant, run, source, (model, plain))?;
            hold_asset(connection, &tenant, run, tool, (model, irradiated))?;
            hold_asset(connection, &tenant, run, product, (model, clean))?;
            complete_run(connection, &tenant, run)?;
            Ok((templates, inputs, [plain, irradiated, extracted, clean]))
        })
        .expect("an irradiated tube, its extract and one it was the tool of");
    for (template, admitted) in [
        (0, [false, true, false, false]),
        (1, [false, true, true, false]),
        (2, [true, false, true, true]),
        (3, [true, false, false, true]),
    ] {
        for (asset, admitted) in assets.into_iter().zip(admitted) {
            let outcome = replica.write(|connection| {
                let run = insert_run(connection, &tenant, templates[template], None)?;
                hold_asset(connection, &tenant, run, inputs[template], (model, asset))?;
                complete_run(connection, &tenant, run)
            });
            if admitted {
                outcome.expect("sample with an admitted history");
            } else {
                assert_message(outcome.expect_err("sample with a refused history"), MISSED_ORIGIN);
            }
        }
    }
}

/// Row T668.
#[test]
fn a_step_takes_no_variable_it_writes() {
    let (mut replica, tenant, _) = lookup_replica();
    let (child, before, mass, parent, [first, second, previous], steps, other) = replica
        .deliver(|connection| {
            let child = insert_template(connection, &tenant, "dry")?;
            let before = insert_required_number(connection, &tenant, child, "before", "input")?;
            set_optional_value(connection, &tenant, child, before, true, None)?;
            let mass = insert_required_number(connection, &tenant, child, "mass", "output")?;
            publish_template(connection, &tenant, child)?;
            let other = insert_template(connection, &tenant, "dry by air")?;
            let aired = insert_required_number(connection, &tenant, other, "mass", "output")?;
            publish_template(connection, &tenant, other)?;
            let parent = insert_template(connection, &tenant, "dry twice")?;
            let first = insert_required_number(connection, &tenant, parent, "first", "local")?;
            let second = insert_required_number(connection, &tenant, parent, "second", "local")?;
            let previous =
                insert_required_number(connection, &tenant, parent, "previous", "local")?;
            set_optional_value(connection, &tenant, parent, previous, true, None)?;
            update(
                procedure_template_variables::table
                    .filter(procedure_template_variables::id.eq(previous)),
            )
            .set((
                procedure_template_variables::previous_of_variable_namespace_id
                    .eq(tenant.namespace()),
                procedure_template_variables::previous_of_variable_id.eq(first),
            ))
            .execute(connection)?;
            let writing = [(mass, first)];
            let taking = [(before, second)];
            let steps = [
                insert_call(connection, &tenant, parent, child, 0, None, &writing)?,
                insert_call(connection, &tenant, parent, child, 1, None, &taking)?,
            ];
            update(
                procedure_template_steps::table.filter(procedure_template_steps::id.eq(steps[0])),
            )
            .set(procedure_template_steps::repeated.eq(true))
            .execute(connection)?;
            insert_alternative(connection, &tenant, steps[1], parent, other, 1)?;
            Ok((child, before, mass, parent, [first, second, previous], steps, (other, aired)))
        })
        .expect("draft of two dryings");
    let mut bind = |step: Uuid, called: (Uuid, Uuid), variable: Uuid| {
        replica.write(|connection| {
            let bound = (parent, variable);
            insert_call_binding(connection, &tenant, step, parent, called.0, called, bound)
        })
    };
    for (step, called, variable) in [
        (steps[0], (child, before), first),
        (steps[1], (child, mass), second),
        (steps[1], other, second),
    ] {
        assert_message(
            bind(step, called, variable).expect_err("step taking what it writes"),
            "step takes a variable it writes",
        );
    }
    bind(steps[0], (child, before), previous).expect("step taking the pass before");
}

/// Rows T114, T118, T430 and T438.
#[test]
fn fixed_arguments_freeze_at_publication() {
    let (mut replica, tenant, _) = lookup_replica();
    let (child, amount, parent, steps) = replica
        .deliver(|connection| {
            let child = insert_template(connection, &tenant, "dry")?;
            let amount = insert_required_number(connection, &tenant, child, "amount", "input")?;
            publish_template(connection, &tenant, child)?;
            let parent = insert_template(connection, &tenant, "plan")?;
            let mut steps = Vec::new();
            for position in 0..2 {
                steps.push(insert_call(connection, &tenant, parent, child, position, None, &[])?);
            }
            Ok((child, amount, parent, steps))
        })
        .expect("draft");
    let fix = |replica: &mut Replica, step: usize| {
        replica.write(|connection| {
            let step = (parent, steps[step]);
            insert_fixed_argument(connection, &tenant, step, (child, amount), 20.0)
        })
    };
    let clear = |replica: &mut Replica| {
        replica.write(|connection| {
            diesel::delete(values::table.filter(values::resource_id.eq(parent))).execute(connection)
        })
    };
    fix(&mut replica, 0).expect("argument of a draft");
    clear(&mut replica).expect("argument taken back");
    // The cascade runs on the server, whose deletion of the owner row reaches
    // the device.
    replica
        .deliver(|connection| {
            diesel::delete(
                procedure_template_argument_values::table
                    .filter(procedure_template_argument_values::parent_template_id.eq(parent)),
            )
            .execute(connection)
        })
        .expect("cascade of the server");
    fix(&mut replica, 0).expect("argument written again");
    replica
        .deliver(|connection| publish_template(connection, &tenant, parent))
        .expect("publication");
    for refused in [
        fix(&mut replica, 1).expect_err("argument of a published template"),
        clear(&mut replica).expect_err("deleted argument of a published template"),
    ] {
        assert_message(refused, "is not a draft, so its definition cannot change");
    }
}

/// Rows T69 and T75.
#[test]
fn the_statement_of_a_step_overrides_that_of_its_template() {
    const WEIGH: usize = 0;
    const DRY: usize = 1;
    const DISCARD: usize = 2;
    const INSPECT: usize = 3;
    let (mut replica, tenant, model) = lookup_replica();
    let (handling, steps, tubes, runs) = replica
        .deliver(|connection| {
            let handling = insert_weighing(connection, &tenant, model, "handle", true)?;
            let parent = insert_template(connection, &tenant, "dry or inspect")?;
            let all = insert_asset_variable(connection, &tenant, parent, model, "tubes", true)?;
            let mut steps = Vec::new();
            for position in 0..4 {
                let bindings = [(handling.tube, all)];
                let callee = handling.template;
                steps.push(insert_call(
                    connection,
                    &tenant,
                    parent,
                    callee,
                    position,
                    Some(all),
                    &bindings,
                )?);
            }
            insert_edge(connection, &tenant, parent, (steps[WEIGH], 0), (steps[DRY], 1))?;
            for (covered, action) in [(None, DISCARD), (Some(steps[DRY]), INSPECT)] {
                let action = Some(steps[action]);
                insert_statement(
                    connection, &tenant, parent, covered, "failure", "step", None, action,
                )?;
            }
            for step in [DISCARD, INSPECT] {
                let covered = Some(steps[step]);
                insert_statement(
                    connection, &tenant, parent, covered, "failure", "nothing", None, None,
                )?;
            }
            publish_template(connection, &tenant, parent)?;
            let mut tubes = Vec::new();
            for name in ["first tube", "second tube"] {
                tubes.push(insert_asset(connection, &tenant, model, name)?);
            }
            let mut runs = Vec::new();
            for _ in 0..2 {
                let run = insert_run(connection, &tenant, parent, None)?;
                let new = new_value(connection, &tenant, parent, all, Reading::default())?;
                let batch = record_value(connection, &tenant, run, all, 1, &new)?;
                for (tube, position) in tubes.iter().zip(1..) {
                    insert_element(connection, &tenant, (run, batch), Some(*tube), position)?;
                }
                runs.push((run, batch));
            }
            Ok((handling, steps, tubes, runs))
        })
        .expect("protocol with two failure steps");
    let handle = |replica: &mut Replica, (run, batch): (Run, Uuid), step: usize, tube: usize| {
        replica.write(|connection| {
            let caller = Some((run, steps[step]));
            let sample = Some((batch, tubes[tube]));
            let status = "in_progress";
            let called =
                insert_run_over(connection, &tenant, handling.template, caller, sample, 1, status)?;
            complete_run(connection, &tenant, called)
        })
    };
    let [lossy, spotless] = [runs[0], runs[1]];
    handle(&mut replica, lossy, WEIGH, 1).expect("weighing");
    for (step, tube) in [(WEIGH, 0), (DRY, 1)] {
        replica
            .write(|connection| {
                insert_decision(
                    connection,
                    &tenant,
                    (lossy.0, steps[step]),
                    lossy.1,
                    (tubes[tube], 1, 1),
                    Outcome::Failure(true, None, Some("The tube broke.")),
                    None,
                )
            })
            .expect("lost tube");
    }
    for (step, expected) in [(DISCARD, "S1.1 S0.1"), (INSPECT, "S0.1 S1.1")] {
        let answered = (lossy.0, steps[step]);
        assert_eq!(situations(replica.connection(), answered, &tubes), expected);
    }
    for (step, tube) in [(DISCARD, 0), (INSPECT, 1)] {
        handle(&mut replica, lossy, step, tube).expect("tube lost at the step answered");
    }
    for (step, tube) in [(WEIGH, 0), (WEIGH, 1), (DRY, 0), (DRY, 1)] {
        handle(&mut replica, spotless, step, tube).expect("handled tube");
    }
    replica
        .write(|connection| complete_run(connection, &tenant, spotless.0))
        .expect("run whose failure steps took no tube");
}

/// The steps of an [`EndedRun`].
const WEIGH: usize = 0;
const DRY: usize = 1;
const STORE: usize = 2;
const DISCARD: usize = 3;
const CHECK: usize = 4;

/// A run over nine tubes that weighs each, dries it in passes, may store it,
/// discards it when it failed, and may check the oven once.
struct EndedRun {
    replica: Replica,
    tenant: Tenant,
    run: Run,
    batch: Uuid,
    tubes: Vec<Uuid>,
    /// The template that weighing, drying, storing and discarding call.
    handling: Uuid,
    steps: Vec<Uuid>,
}

impl EndedRun {
    fn new() -> Self {
        let (mut replica, tenant, model) = lookup_replica();
        let (run, batch, tubes, handling, steps) = replica
            .deliver(|connection| {
                let handling = insert_weighing(connection, &tenant, model, "handle", true)?;
                let check = insert_template(connection, &tenant, "check the oven")?;
                publish_template(connection, &tenant, check)?;
                let parent = insert_template(connection, &tenant, "dry for a day")?;
                let all = insert_asset_variable(connection, &tenant, parent, model, "tubes", true)?;
                let mut steps = Vec::new();
                for position in 0..=3 {
                    steps.push(insert_call(
                        connection,
                        &tenant,
                        parent,
                        handling.template,
                        position,
                        Some(all),
                        &[(handling.tube, all)],
                    )?);
                }
                steps.push(insert_call(connection, &tenant, parent, check, 4, None, &[])?);
                for (before, after) in [(0, 1), (1, 2)] {
                    let [edge, next] =
                        [before, after].map(|place| (steps[place], i32::try_from(place).unwrap()));
                    insert_edge(connection, &tenant, parent, edge, next)?;
                }
                for (place, step) in steps.iter().enumerate() {
                    update(
                        procedure_template_steps::table
                            .filter(procedure_template_steps::id.eq(*step)),
                    )
                    .set((
                        procedure_template_steps::repeated.eq(place == DRY),
                        procedure_template_steps::optional.eq(place == STORE || place == CHECK),
                        procedure_template_steps::waits_for_batch.eq(false),
                    ))
                    .execute(connection)?;
                }
                let discard = Some(steps[DISCARD]);
                insert_statement(
                    connection, &tenant, parent, None, "failure", "step", None, discard,
                )?;
                for step in [steps[DISCARD], steps[CHECK]] {
                    let covered = Some(step);
                    insert_statement(
                        connection, &tenant, parent, covered, "failure", "nothing", None, None,
                    )?;
                }
                publish_template(connection, &tenant, parent)?;
                let run = insert_run(connection, &tenant, parent, None)?;
                let new = new_value(connection, &tenant, parent, all, Reading::default())?;
                let batch = record_value(connection, &tenant, run, all, 1, &new)?;
                let mut tubes = Vec::new();
                for position in 1..=9 {
                    let name = format!("tube {position}");
                    let tube = insert_asset(connection, &tenant, model, &name)?;
                    insert_element(connection, &tenant, (run, batch), Some(tube), position)?;
                    tubes.push(tube);
                }
                Ok((run, batch, tubes, handling.template, steps))
            })
            .expect("protocol with a discarding step");
        Self { replica, tenant, run, batch, tubes, handling, steps }
    }

    /// Inserts a run of `step` over `tube` at its first pass.
    fn handle(&mut self, step: usize, tube: usize, status: &str) -> QueryResult<Run> {
        self.handle_at(step, tube, 1, status)
    }

    /// Inserts a run of `step` over `tube` at `pass`.
    fn handle_at(&mut self, step: usize, tube: usize, pass: i64, status: &str) -> QueryResult<Run> {
        let Self { replica, tenant, run, batch, tubes, handling, steps } = self;
        let sample = Some((*batch, tubes[tube]));
        replica.write(|connection| {
            let caller = Some((*run, steps[step]));
            insert_run_over(connection, tenant, *handling, caller, sample, pass, status)
        })
    }

    /// Records the batch anew as `version`, over the tubes `kept` names.
    fn regroup(&mut self, all: Uuid, version: i32, kept: &[usize]) {
        let Self { replica, tenant, run, tubes, .. } = self;
        replica
            .write(|connection| {
                let new = new_value(connection, tenant, run.template, all, Reading::default())?;
                let batch = record_value(connection, tenant, *run, all, version, &new)?;
                for (tube, position) in kept.iter().zip(1..) {
                    let tube = Some(tubes[*tube]);
                    insert_element(connection, tenant, (*run, batch), tube, position)?;
                }
                insert_correction(connection, tenant, *run, all, version, false)
            })
            .expect("new version of the batch");
    }

    /// Ends `run` as `status`, with `note`.
    fn close(&mut self, run: Run, status: &str, note: Option<&str>) -> QueryResult<usize> {
        let namespace = self.tenant.namespace();
        self.replica.write(|connection| {
            update(aps::procedures::table.find((namespace, run.id)))
                .set((
                    aps::procedures::status_id.eq(status),
                    aps::procedures::ended_at.eq(TimestampUTC::now()),
                    aps::procedures::note.eq(note),
                ))
                .execute(connection)
        })
    }

    /// Decides on `tube` at the first pass of `step`.
    fn decide(&mut self, step: usize, tube: usize, outcome: Outcome<'_>) -> QueryResult<Uuid> {
        let Self { replica, tenant, run, batch, tubes, steps, .. } = self;
        let sample = (tubes[tube], 1, 1);
        // A server's delivery, since the read a decision without a proposal
        // leaves unwritten is not what these tests are about.
        replica.deliver(|connection| {
            insert_decision(connection, tenant, (*run, steps[step]), *batch, sample, outcome, None)
        })
    }

    /// Skips `step` for `tube` at `pass`.
    fn skip(&mut self, step: usize, tube: usize, pass: i64, note: &str) -> QueryResult<Uuid> {
        let Self { replica, tenant, run, batch, tubes, steps, .. } = self;
        let sample = (tubes[tube], pass, 1);
        let skipped = Outcome::Skip(Some(note));
        replica.write(|connection| {
            insert_decision(connection, tenant, (*run, steps[step]), *batch, sample, skipped, None)
        })
    }

    /// Ends `step` for the tubes that [`Self::end_tube`] names.
    fn end(&mut self, step: Uuid, reason: &str) -> QueryResult<Uuid> {
        let Self { replica, tenant, run, .. } = self;
        let namespace = tenant.namespace();
        let organization = tenant.organization();
        let stop = Uuid::new_v4();
        replica.write(|connection| {
            insert_into(aps::procedure_step_stops::table)
                .values((
                    aps::procedure_step_stops::namespace_id.eq(namespace),
                    aps::procedure_step_stops::id.eq(stop),
                    aps::procedure_step_stops::organization_namespace_id
                        .eq(organization.namespace_id),
                    aps::procedure_step_stops::organization_id.eq(organization.id),
                    aps::procedure_step_stops::parent_procedure_namespace_id.eq(namespace),
                    aps::procedure_step_stops::parent_procedure_id.eq(run.id),
                    aps::procedure_step_stops::parent_template_namespace_id.eq(namespace),
                    aps::procedure_step_stops::parent_template_id.eq(run.template),
                    aps::procedure_step_stops::step_namespace_id.eq(namespace),
                    aps::procedure_step_stops::step_id.eq(step),
                    aps::procedure_step_stops::stop_kind_id.eq("ended"),
                    aps::procedure_step_stops::reason.eq(reason),
                    aps::procedure_step_stops::stopped_by_id.eq(tenant.user()),
                    aps::procedure_step_stops::stopped_at.eq(TimestampUTC::now()),
                ))
                .execute(connection)?;
            Ok(stop)
        })
    }

    /// Names `tube` at `pass` under the end `stop`.
    fn end_tube(&mut self, stop: Uuid, tube: usize, pass: i64) -> QueryResult<Uuid> {
        let Self { replica, tenant, run, batch, tubes, .. } = self;
        let namespace = tenant.namespace();
        let organization = tenant.organization();
        let ended = Uuid::new_v4();
        replica.write(|connection| {
            insert_into(aps::procedure_step_stop_samples::table)
                .values((
                    aps::procedure_step_stop_samples::namespace_id.eq(namespace),
                    aps::procedure_step_stop_samples::id.eq(ended),
                    aps::procedure_step_stop_samples::organization_namespace_id
                        .eq(organization.namespace_id),
                    aps::procedure_step_stop_samples::organization_id.eq(organization.id),
                    aps::procedure_step_stop_samples::stop_namespace_id.eq(namespace),
                    aps::procedure_step_stop_samples::stop_id.eq(stop),
                    aps::procedure_step_stop_samples::stop_kind_id.eq("ended"),
                    aps::procedure_step_stop_samples::parent_procedure_namespace_id.eq(namespace),
                    aps::procedure_step_stop_samples::parent_procedure_id.eq(run.id),
                    aps::procedure_step_stop_samples::for_each_value_namespace_id.eq(namespace),
                    aps::procedure_step_stop_samples::for_each_value_id.eq(*batch),
                    aps::procedure_step_stop_samples::asset_namespace_id.eq(namespace),
                    aps::procedure_step_stop_samples::asset_id.eq(tubes[tube]),
                    aps::procedure_step_stop_samples::iteration.eq(pass),
                ))
                .execute(connection)?;
            Ok(ended)
        })
    }

    /// Reverses the end of the tube that `ended` names.
    fn reverse(&mut self, ended: Uuid, reason: &str) -> QueryResult<usize> {
        let Self { replica, tenant, run, .. } = self;
        let person = (tenant.namespace(), tenant.user());
        replica.write(|connection| {
            insert_reversal(connection, tenant, person, (run.id, ended), reason)
        })
    }

    fn assert_states(&mut self, step: usize, expected: &str) {
        let called = (self.run, self.steps[step]);
        assert_eq!(situations(self.replica.connection(), called, &self.tubes), expected);
    }
}

/// The replica judges no decision by where its tube stands, which reads the
/// batch past row-level security. It shows the performer where each tube is.
///
/// Rows T142, T144, T199, T233, T235, T238, T241, T260, T265, T269, T271, T277,
/// T280, T282, T283, T284, T285, T315, T316, T317, T318, T319, T320, T321,
/// T322, T323, T447, T580, T581, T582, T583, T585, T587, T588, T589, T590 and
/// T645.
#[test]
fn each_event_moves_the_tube_it_names() {
    let mut day = EndedRun::new();
    for tube in 0..8 {
        let weighing = day.handle(WEIGH, tube, "in_progress").expect("weighing");
        day.close(weighing, "completed", None).expect("weighed tube");
    }
    let dried = (1..=5)
        .map(|tube| day.handle(DRY, tube, "in_progress").expect("drying"))
        .collect::<Vec<_>>();
    for tube in [1, 4, 5] {
        day.close(dried[tube - 1], "completed", None).expect("dried tube");
    }
    day.close(dried[1], "aborted", Some("The oven lost power.")).expect("aborted drying");
    let [again, done] = ["again", "done"].map(|outcome| Outcome::Loop(outcome, None, None));
    let skipped = Outcome::Skip(Some("The tube is dry already."));
    let burst = Outcome::Failure(true, None, Some("The tube burst."));
    day.decide(DRY, 1, again).expect("another pass");
    day.decide(DRY, 5, done).expect("dry tube");
    day.decide(DRY, 6, skipped).expect("skipped tube");
    day.decide(DRY, 7, burst).expect("failed tube");
    day.assert_states(DRY, "S1.1 S4.1 S6.1 S2.1 S3.1 S5.1 S7.1 S8.1 S0.1");
    day.assert_states(STORE, "S0.1 S0.1 S0.1 S0.1 S0.1 S1.1 S1.1 S0.1 S0.1");

    let second = day.handle_at(DRY, 1, 2, "in_progress").expect("second pass");
    let anew = day.handle(DRY, 2, "in_progress").expect("new attempt");
    day.assert_states(DRY, "S1.1 S2.2 S2.1 S2.1 S3.1 S5.1 S7.1 S8.1 S0.1");
    day.close(second, "completed", None).expect("dried twice");
    day.close(anew, "failed", Some("The oven broke.")).expect("failed attempt");
    day.assert_states(DRY, "S1.1 S3.2 S6.1 S2.1 S3.1 S5.1 S7.1 S8.1 S0.1");
    day.decide(DRY, 0, skipped).expect("ready tube skipped");
    day.decide(DRY, 2, skipped).expect("aborted tube skipped");
    day.decide(DRY, 4, burst).expect("tube that failed awaiting its decision");
    day.assert_states(DRY, "S7.1 S3.2 S7.1 S2.1 S8.1 S5.1 S7.1 S8.1 S0.1");

    let batch = procedure_values::table
        .filter(procedure_values::id.eq(day.batch))
        .select(procedure_values::variable_id)
        .first::<Uuid>(day.replica.connection())
        .expect("variable of the batch");
    let EndedRun { replica, tenant, tubes, .. } = &mut day;
    let model = assets::table
        .filter(assets::id.eq(tubes[0]))
        .select(assets::model_id)
        .first::<Uuid>(replica.connection())
        .expect("model of a tube");
    let late = replica
        .deliver(|connection| insert_asset(connection, tenant, model, "late tube"))
        .expect("late tube");
    tubes.push(late);
    day.regroup(batch, 2, &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9]);
    day.assert_states(DRY, "S7.1 S3.2 S7.1 S2.1 S8.1 S5.1 S7.1 S8.1 S0.1 S0.1");
    day.assert_states(WEIGH, "S5.1 S5.1 S5.1 S5.1 S5.1 S5.1 S5.1 S5.1 S1.1 S1.1");
    day.regroup(batch, 3, &[0, 1, 2, 3, 4, 5, 6, 7, 8]);
    day.tubes.pop();
    day.assert_states(DRY, "S7.1 S3.2 S7.1 S2.1 S8.1 S5.1 S7.1 S8.1 S0.1");

    day.close(dried[2], "aborted", Some("The day is over.")).expect("aborted drying");
    let parent = day.run;
    day.close(parent, "aborted", Some("The day is over.")).expect("aborted day");
    day.assert_states(DRY, "S7.1 S3.2 S7.1 S6.1 S8.1 S5.1 S7.1 S8.1 S0.1");
}

/// Rows T178, T248, T249, T250, T252, T255, T256, T258 and T306.
#[test]
fn a_correction_flags_the_decisions_that_read_it() {
    let mut run = DecisionRun::new();
    let weigh = (run.weigh.template, run.weigh.mass);
    let hand = (run.hand.template, run.hand.mass);
    let dry = (run.dry.template, run.dry.mass);
    let tubes = run.tubes;
    let mut weighed = Vec::new();
    for (tube, asset) in tubes.iter().enumerate() {
        weighed.push(run.perform(0, weigh, (tube, 1), Some(20.0)).expect("weighing").0);
        run.settle(1, (*asset, 1, 1), Outcome::Branch(hand.0, Some(hand.0)), None).expect("choice");
        run.perform(1, hand, (tube, 1), None).expect("grinding");
    }
    let broken = Some("It broke.");
    let mut corrected = Vec::new();
    for (tube, outcome) in [
        Outcome::Loop("again", Some("again"), None),
        Outcome::Loop("done", Some("done"), None),
        Outcome::Loop("failed", Some("failed"), broken),
    ]
    .into_iter()
    .enumerate()
    {
        let (drying, moisture) = run.perform(2, dry, (tube, 1), Some(12.0)).expect("drying");
        let decision = run.settle(2, (tubes[tube], 1, 1), outcome, None).expect("decision");
        let read = Form::Stored(drying, moisture.expect("moisture"));
        run.read(decision, "moisture", &[read]).expect("read of an uploaded decision");
        corrected.push((decision, drying));
    }
    let kept = Outcome::Failure(false, Some(true), None);
    let cold = Some("It was kept cold.");
    run.settle(2, (tubes[3], 1, 1), kept, cold).expect("declined while ready");
    run.settle(2, (tubes[0], 2, 1), kept, cold).expect("declined before the next pass");
    run.assert_states(2, "S4.1 S5.1 S8.1 S1.1");
    let confirmed = Outcome::Failure(true, Some(true), None);
    let confirmed = run.settle(2, (tubes[0], 2, 2), confirmed, None).expect("confirmed failure");
    run.read(confirmed, "now", &[Form::Now]).expect("cause of the failure");
    run.assert_states(2, "S8.1 S5.1 S8.1 S1.1");
    assert_eq!(run.flags(), []);

    let DecisionRun { replica, tenant, .. } = &mut run;
    let mut flagged = replica
        .write(|connection| {
            corrected
                .iter()
                .map(|(decision, drying)| {
                    let moisture =
                        correct_number(connection, tenant, *drying, dry.1, 2, 9.0, false)?;
                    Ok((*decision, moisture))
                })
                .collect::<QueryResult<Vec<_>>>()
        })
        .expect("corrected moistures");
    replica
        .write(|connection| {
            weighed.iter().try_for_each(|weighing| {
                correct_number(connection, tenant, *weighing, weigh.1, 2, 21.0, false).map(drop)
            })
        })
        .expect("corrected masses no decision read");
    let mut flags = run.flags();
    flagged.sort_unstable();
    flags.sort_unstable();
    assert_eq!(flags, flagged);
}

/// Rows T211, T212, T228, T304 and T464.
#[test]
fn an_end_leaves_the_tubes_that_come_after_it() {
    let mut day = EndedRun::new();
    for tube in 0..2 {
        let weighing = day.handle(WEIGH, tube, "in_progress").expect("weighing");
        day.close(weighing, "completed", None).expect("weighed tube");
    }
    let drying = day.handle(DRY, 1, "in_progress").expect("drying");
    day.close(drying, "completed", None).expect("dried tube");
    let stop = day.end(day.steps[DRY], "The oven broke.").expect("end of the drying");
    let ended = day.end_tube(stop, 0, 1).expect("ended tube");
    day.decide(DRY, 1, Outcome::Loop("failed", None, Some("It burnt."))).expect("failed pass");
    for tube in [2, 3] {
        let weighing = day.handle(WEIGH, tube, "in_progress").expect("late weighing");
        day.close(weighing, "completed", None).expect("late tube");
    }
    day.assert_states(DRY, "S8.1 S8.1 S1.1 S1.1 S0.1 S0.1 S0.1 S0.1 S0.1");
    day.handle(DRY, 2, "in_progress").expect("run that takes a late tube");
    day.end_tube(stop, 3, 1).expect("late tube under the same end");
    day.assert_states(DRY, "S8.1 S8.1 S2.1 S8.1 S0.1 S0.1 S0.1 S0.1 S0.1");
    day.close(day.run, "aborted", Some("The day is over.")).expect("aborted day");
    assert_message(
        day.reverse(ended, "The oven works again.").expect_err("reversal after the day"),
        "is aborted, so its stops cannot change",
    );
}

/// Rows T7, T194, T201, T202, T204, T205, T209, T210, T211, T212, T213, T214,
/// T217, T218, T219, T220, T221, T222, T225, T227, T228, T239, T263, T286,
/// T287, T288, T289, T290, T291, T292, T304, T314, T323, T439, T443, T464,
/// T466, T647 and T648.
#[test]
fn an_end_fails_the_ready_tubes_until_reversed() {
    let mut day = EndedRun::new();
    let (parent, dry, check) = (day.run, day.steps[DRY], day.steps[CHECK]);
    for tube in 0..8 {
        let weighing = day.handle(WEIGH, tube, "in_progress").expect("weighing");
        day.close(weighing, "completed", None).expect("weighed tube");
    }
    let dried = (1..8)
        .map(|tube| day.handle(DRY, tube, "in_progress").expect("drying"))
        .collect::<Vec<_>>();
    for tube in [1, 4, 5] {
        day.close(dried[tube - 1], "completed", None).expect("dried tube");
    }
    day.close(dried[1], "aborted", Some("The oven lost power.")).expect("aborted drying");
    let [again, done] = ["again", "done"].map(|outcome| Outcome::Loop(outcome, None, None));
    day.decide(DRY, 1, again).expect("another pass");
    day.decide(DRY, 5, done).expect("dry tube");
    day.assert_states(DRY, "S1.1 S4.1 S6.1 S2.1 S3.1 S5.1 S2.1 S2.1 S0.1");

    let broken = "The oven broke.";
    for (step, reason, refusal) in [
        (Uuid::new_v4(), broken, "new row violates row-level security policy"),
        (check, broken, "Step does not iterate a collection"),
        (dry, "", "procedure_step_stops_reason"),
    ] {
        assert_message(day.end(step, reason).expect_err(refusal), refusal);
    }
    let stop = day.end(dry, broken).expect("end of the drying");
    let ended =
        [(0, 1), (1, 2), (2, 1)].map(|(tube, pass)| day.end_tube(stop, tube, pass).expect("end"));
    assert_message(day.end_tube(stop, 0, 1).expect_err("tube ended twice"), "UNIQUE constraint");
    day.assert_states(DRY, "S8.1 S8.1 S8.1 S2.1 S3.1 S5.1 S2.1 S2.1 S0.1");
    day.assert_states(STORE, "S0.1 S0.1 S0.1 S0.1 S0.1 S1.1 S0.1 S0.1 S0.1");
    day.assert_states(DISCARD, "S1.1 S1.1 S1.1 S0.1 S0.1 S0.1 S0.1 S0.1 S0.1");

    assert_message(
        day.close(dried[6], "failed", None).expect_err("failure without a note"),
        "procedures_failed_times_and_note",
    );
    day.close(dried[2], "completed", None).expect("drying under way at the end");
    day.decide(DRY, 3, done).expect("dry after the end");
    day.decide(DRY, 4, again).expect("wet after the end");
    day.close(dried[5], "aborted", Some("The oven broke.")).expect("aborted after the end");
    day.close(dried[6], "failed", Some("The oven broke.")).expect("failed after the end");
    let weighing = day.handle(WEIGH, 8, "in_progress").expect("late weighing");
    day.close(weighing, "completed", None).expect("late tube");
    day.assert_states(DRY, "S8.1 S8.1 S8.1 S5.1 S4.1 S5.1 S6.1 S6.1 S1.1");

    let works = "The oven works again.";
    assert_message(
        day.reverse(ended[1], "").expect_err("reversal without a reason"),
        "procedure_stop_reversals_reason",
    );
    day.reverse(ended[1], works).expect("reversal");
    assert_message(day.reverse(ended[1], works).expect_err("second reversal"), "UNIQUE constraint");
    day.assert_states(DRY, "S8.1 S4.1 S8.1 S5.1 S4.1 S5.1 S6.1 S6.1 S1.1");
    let discarding = day.handle(DISCARD, 0, "in_progress").expect("discarding");
    day.close(discarding, "completed", None).expect("discarded tube");
    day.assert_states(DISCARD, "S5.1 S0.1 S1.1 S0.1 S0.1 S0.1 S0.1 S0.1 S0.1");

    let planned = day.handle(DRY, 8, "planned").expect("planned drying");
    assert_message(
        day.close(planned, "skipped", Some("The oven is full.")).expect_err("skipped run"),
        "is skipped on a step that takes samples, where a skip decision takes its place",
    );
    day.close(planned, "aborted", Some("The oven is full.")).expect("dropped plan");
    for (tube, pass) in [(1, 2), (4, 2), (6, 1), (7, 1), (8, 1)] {
        day.skip(DRY, tube, pass, "The day is over.").expect("skipped drying");
    }
    day.decide(STORE, 5, Outcome::Skip(None)).expect("storage left out");
    day.assert_states(DRY, "S8.1 S7.1 S8.1 S5.1 S7.1 S5.1 S7.1 S7.1 S7.1");
    day.close(parent, "completed", None).expect("closed day");
    assert_message(
        day.end(dry, broken).expect_err("end after the day"),
        "is completed, so its steps cannot stop",
    );
    assert_message(
        day.end_tube(stop, 3, 1).expect_err("tube ended after the day"),
        "is completed, so its steps cannot stop",
    );
    assert_message(
        day.reverse(ended[2], works).expect_err("reversal after the day"),
        "is completed, so its stops cannot change",
    );
}

const UNBLINDED: &str = "Recorder reads the hidden value";
const UNEXPLAINED_BLINDING: &str = "Strict blinding requirement needs a reason";

/// A procedure measuring the infarct of an animal whose group is hidden.
struct Blinded {
    template: Uuid,
    animal: Uuid,
    size: Uuid,
    requirement: Uuid,
}

/// Starts a run of `blinded` on `animal` and records its infarct size, with the
/// answer of its recorder where one is given.
fn measure_infarct(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    blinded: &Blinded,
    animal: (Uuid, Uuid),
    answer: Option<(Option<Uuid>, Option<&str>)>,
) -> QueryResult<Run> {
    let run = insert_run(connection, tenant, blinded.template, None)?;
    hold_asset(connection, tenant, run, blinded.animal, animal)?;
    record_number(connection, tenant, run, blinded.size, 1, 12.0)?;
    if let Some(answer) = answer {
        insert_origin_deviation(connection, tenant, run, blinded.requirement, answer)?;
    }
    Ok(run)
}

/// Allocates `animal` to a group in a run of `allocate`.
fn allocate_group(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    (allocate, held, group): (Uuid, Uuid, Uuid),
    animal: (Uuid, Uuid),
) -> QueryResult<()> {
    let run = insert_run(connection, tenant, allocate, None)?;
    hold_asset(connection, tenant, run, held, animal)?;
    record_number(connection, tenant, run, group, 1, 1.0)?;
    complete_run(connection, tenant, run)?;
    Ok(())
}

/// Rows T498, T500, T501, T502, T504, T505 and T506.
#[test]
fn a_device_asks_whether_its_recorder_was_blind() {
    let (mut replica, tenant, model) = lookup_replica();
    let (allocate, [strict, guided, sourced], [animal, unallocated, section]) = replica
        .deliver(|connection| {
            let allocate = insert_template(connection, &tenant, "allocate to group")?;
            let held =
                insert_asset_variable(connection, &tenant, allocate, model, "animal", false)?;
            let group = insert_number_variable(
                connection, &tenant, allocate, "group", "output", MILLIGRAMS,
            )?;
            let cut = insert_template(connection, &tenant, "cut a section")?;
            let held_in_cut = [("whole", "consumed", false), ("slice", "produced", false)];
            let whole = insert_held_variable(connection, &tenant, cut, model, held_in_cut[0])?;
            let slice = insert_held_variable(connection, &tenant, cut, model, held_in_cut[1])?;
            let mut measure = |name, enforcement: &str, through_sources| {
                let template = insert_template(connection, &tenant, name)?;
                let animal =
                    insert_asset_variable(connection, &tenant, template, model, "measured", false)?;
                let size = insert_number_variable(
                    connection, &tenant, template, "size", "output", MILLIGRAMS,
                )?;
                let requirement = Requirement {
                    template,
                    input: (animal, "asset"),
                    owner: &tenant,
                    required: (allocate, held),
                    presence: "hidden",
                    through_sources,
                    maximum_age: None,
                    hidden: Some(group),
                };
                let requirement = insert_requirement(connection, &tenant, requirement)?;
                update(
                    procedure_template_origin_requirements::table
                        .filter(procedure_template_origin_requirements::id.eq(requirement)),
                )
                .set(procedure_template_origin_requirements::range_enforcement_id.eq(enforcement))
                .execute(connection)?;
                Ok::<_, Error>(Blinded { template, animal, size, requirement })
            };
            let measured = [
                measure("measure infarct size", "strict", false)?,
                measure("measure infarct size, guided", "guideline", false)?,
                measure("measure a section", "strict", true)?,
            ];
            let templates = measured.iter().map(|measured| measured.template);
            for template in [allocate, cut].into_iter().chain(templates) {
                publish_template(connection, &tenant, template)?;
            }
            let animal = insert_asset(connection, &tenant, model, "animal")?;
            let unallocated = insert_asset(connection, &tenant, model, "unallocated animal")?;
            let section = insert_asset(connection, &tenant, model, "section")?;
            allocate_group(connection, &tenant, (allocate, held, group), (model, animal))?;
            let run = insert_run(connection, &tenant, cut, None)?;
            hold_asset(connection, &tenant, run, whole, (model, animal))?;
            hold_asset(connection, &tenant, run, slice, (model, section))?;
            complete_run(connection, &tenant, run)?;
            Ok(((allocate, held, group), measured, [animal, unallocated, section]))
        })
        .expect("an allocated animal and its section");
    let me = tenant.user();
    let mut measure = |blinded: &Blinded, animal: Uuid, answer| {
        replica.write(|connection| {
            measure_infarct(connection, &tenant, blinded, (model, animal), answer)
        })
    };
    let blind = measure(&strict, unallocated, None).expect("infarct of an animal without a group");
    measure(&strict, section, None).expect("section whose sources nobody asks about");
    for (blinded, animal) in [(&strict, animal), (&guided, animal), (&sourced, section)] {
        assert_message(
            measure(blinded, animal, None).map(|run| run.id).expect_err("unblinded recorder"),
            UNBLINDED,
        );
    }
    let unexplained = Some((Some(me), None));
    let waiting = measure(&strict, animal, unexplained).expect("infarct with an answer");
    let guided = measure(&guided, animal, unexplained).expect("guided infarct with an answer");
    measure(&sourced, section, unexplained).expect("section with an answer");
    assert_message(
        replica
            .write(|connection| {
                insert_origin_deviation(
                    connection,
                    &tenant,
                    waiting,
                    strict.requirement,
                    (Some(me), Some("Asked twice.")),
                )
            })
            .expect_err("second answer of one person"),
        "UNIQUE constraint failed",
    );
    replica
        .write(|connection| complete_run(connection, &tenant, guided))
        .expect("a guideline asks for no reason");
    let complete = |replica: &mut Replica, run: Run| {
        replica.write(|connection| complete_run(connection, &tenant, run))
    };
    assert_message(
        complete(&mut replica, waiting).expect_err("answer without a reason"),
        UNEXPLAINED_BLINDING,
    );
    replica
        .write(|connection| {
            update(
                aps::procedure_origin_deviations::table
                    .filter(aps::procedure_origin_deviations::procedure_id.eq(waiting.id)),
            )
            .set(aps::procedure_origin_deviations::reason.eq("I allocated the animals."))
            .execute(connection)
        })
        .expect("reason of the recorder");
    complete(&mut replica, waiting).expect("explained infarct");

    replica
        .deliver(|connection| allocate_group(connection, &tenant, allocate, (model, unallocated)))
        .expect("the study is unblinded");
    complete(&mut replica, blind).expect("infarct measured before");
    assert_eq!(count_answers(&mut replica, blind), 0);

    let recorded = replica
        .deliver(|connection| {
            let colleague = Uuid::new_v4();
            insert_user(connection, colleague)?;
            let recorder = (Some(colleague), None);
            let mut recorded = Vec::new();
            for reason in [None, Some("The label showed the group.")] {
                let run = insert_run(connection, &tenant, strict.template, None)?;
                let reading = Reading { model: Some(model), ..Reading::default() };
                let new = new_value(connection, &tenant, run.template, strict.animal, reading)?;
                let variable = strict.animal;
                let held = record_value_as(connection, &tenant, run, variable, 1, &new, recorder)?;
                name_asset(connection, &tenant, run, held, animal)?;
                let reading = Reading { float: Some(12.0), ..Reading::default() };
                let new = new_value(connection, &tenant, run.template, strict.size, reading)?;
                record_value_as(connection, &tenant, run, strict.size, 1, &new, recorder)?;
                if reason.is_some() {
                    let answer = (Some(colleague), reason);
                    insert_origin_deviation(connection, &tenant, run, strict.requirement, answer)?;
                }
                recorded.push(run);
            }
            Ok(recorded)
        })
        .expect("two infarcts a colleague measured");
    complete(&mut replica, recorded[0]).expect("completion by who records nothing");
    assert_eq!(count_answers(&mut replica, recorded[0]), 0);
    replica
        .write(|connection| {
            let answer = (Some(me), Some("I allocated the animals."));
            insert_origin_deviation(connection, &tenant, recorded[1], strict.requirement, answer)
        })
        .expect("answer beside the one of the colleague");
    assert_eq!(count_answers(&mut replica, recorded[1]), 2);
}

/// Rows T439 and T629.
#[test]
fn a_device_waits_for_the_reason_of_a_flagged_recorder() {
    let (mut replica, tenant, model) = lookup_replica();
    let (blinded, run, closed) = replica
        .deliver(|connection| {
            let origin = insert_origin(connection, &tenant, model)?;
            let requirement = Requirement {
                input: (origin.patient, "asset"),
                required: (origin.required, origin.animal),
                presence: "hidden",
                hidden: Some(origin.weight),
                ..weight_requirement(&tenant, &origin)
            };
            let requirement = insert_requirement(connection, &tenant, requirement)?;
            publish_template(connection, &tenant, origin.required)?;
            publish_template(connection, &tenant, origin.requiring)?;
            let namespace = tenant.namespace();
            let organization = tenant.organization();
            let run = insert_run(connection, &tenant, origin.requiring, None)?;
            let closed = insert_run(connection, &tenant, origin.requiring, None)?;
            for flagged in [run, closed] {
                record_number(connection, &tenant, flagged, origin.load, 1, 20.0)?;
                if flagged.id == closed.id {
                    complete_run(connection, &tenant, closed)?;
                }
                insert_into(aps::procedure_origin_flags::table)
                    .values((
                        aps::procedure_origin_flags::namespace_id.eq(namespace),
                        aps::procedure_origin_flags::id.eq(Uuid::new_v4()),
                        aps::procedure_origin_flags::organization_namespace_id
                            .eq(organization.namespace_id),
                        aps::procedure_origin_flags::organization_id.eq(organization.id),
                        aps::procedure_origin_flags::procedure_namespace_id.eq(namespace),
                        aps::procedure_origin_flags::procedure_id.eq(flagged.id),
                        aps::procedure_origin_flags::requirement_template_namespace_id
                            .eq(namespace),
                        aps::procedure_origin_flags::requirement_template_id.eq(flagged.template),
                        aps::procedure_origin_flags::requirement_namespace_id.eq(namespace),
                        aps::procedure_origin_flags::requirement_id.eq(requirement),
                        aps::procedure_origin_flags::presence_id.eq("hidden"),
                        aps::procedure_origin_flags::person_id.eq(tenant.user()),
                        aps::procedure_origin_flags::flagged_at.eq(TimestampUTC::now()),
                    ))
                    .execute(connection)?;
            }
            Ok((requirement, run, closed))
        })
        .expect("two runs whose recorder the server names");
    assert_message(
        replica
            .write(|connection| complete_run(connection, &tenant, run))
            .expect_err("flag without a reason"),
        UNEXPLAINED_BLINDING,
    );
    replica
        .write(|connection| {
            let answer = (Some(tenant.user()), Some("I allocated the animals."));
            insert_origin_deviation(connection, &tenant, run, blinded, answer)?;
            insert_origin_deviation(connection, &tenant, closed, blinded, answer)?;
            complete_run(connection, &tenant, run)
        })
        .expect("reasons of the flagged recorder");
    let statuses = aps::procedures::table
        .filter(aps::procedures::id.eq_any([run.id, closed.id]))
        .select(aps::procedures::status_id)
        .load::<String>(replica.connection())
        .expect("statuses");
    assert_eq!(statuses, ["completed", "completed"]);
}

diesel::table! {
    /// The view `sample_time_limits`.
    sample_time_limits (parent_procedure_id, step_id, asset_id) {
        parent_procedure_id -> rosetta_uuid::diesel_impls::Uuid,
        step_id -> rosetta_uuid::diesel_impls::Uuid,
        asset_id -> rosetta_uuid::diesel_impls::Uuid,
        runs_out_at -> rosetta_utc::diesel_impls::TimestampUTC,
    }
}

const SECONDS: (&str, &str, &str) = ("duration", "s", "s");

/// Limits the start of `step` of `template` to the time `duration` holds after
/// `from_step` ended.
fn insert_time_limit(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    template: Uuid,
    (step, from_step): (Uuid, Uuid),
    duration: Uuid,
) -> QueryResult<usize> {
    let organization = tenant.organization();
    let namespace = tenant.namespace();
    insert_into(procedure_template_step_time_limits::table)
        .values((
            procedure_template_step_time_limits::step_namespace_id.eq(namespace),
            procedure_template_step_time_limits::step_id.eq(step),
            procedure_template_step_time_limits::from_step_namespace_id.eq(namespace),
            procedure_template_step_time_limits::from_step_id.eq(from_step),
            procedure_template_step_time_limits::parent_template_namespace_id.eq(namespace),
            procedure_template_step_time_limits::parent_template_id.eq(template),
            procedure_template_step_time_limits::organization_namespace_id
                .eq(organization.namespace_id),
            procedure_template_step_time_limits::organization_id.eq(organization.id),
            procedure_template_step_time_limits::duration_variable_namespace_id.eq(namespace),
            procedure_template_step_time_limits::duration_variable_id.eq(duration),
        ))
        .execute(connection)
}

/// A draft that washes, dries, weighs and stores each tube. It limits nothing
/// yet.
struct TimedProtocol {
    template: Uuid,
    /// The template the steps over the tubes call.
    handling: Uuid,
    tubes: Uuid,
    /// The washing, drying, weighing and storing.
    steps: [Uuid; 4],
    /// The time after the drying, 30 minutes by default.
    dried: Uuid,
    /// The time after the washing, 60 minutes by default.
    washed: Uuid,
}

fn insert_timed_protocol(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    model: Uuid,
) -> QueryResult<TimedProtocol> {
    let handling = insert_weighing(connection, tenant, model, "handle", true)?;
    let template = insert_template(connection, tenant, "weigh in time")?;
    let tubes = insert_asset_variable(connection, tenant, template, model, "tubes", true)?;
    let mut durations = [tubes; 2];
    for (duration, (name, seconds)) in
        durations.iter_mut().zip([("time after drying", 1800.0), ("time after washing", 3600.0)])
    {
        *duration = insert_number_variable(connection, tenant, template, name, "input", SECONDS)?;
        update(value_declarations::table.filter(value_declarations::id.eq(*duration)))
            .set(value_declarations::maximum_float.eq(86_400.0))
            .execute(connection)?;
        set_optional_value(connection, tenant, template, *duration, true, Some(seconds))?;
    }
    let mut steps = [tubes; 4];
    for (step, position) in steps.iter_mut().zip(0..) {
        let bound = [(handling.tube, tubes)];
        let called = handling.template;
        *step = insert_call(connection, tenant, template, called, position, Some(tubes), &bound)?;
    }
    for (before, after) in [(0, 1), (1, 2)] {
        let [edge, next] =
            [before, after].map(|place| (steps[place], i32::try_from(place).unwrap()));
        insert_edge(connection, tenant, template, edge, next)?;
    }
    update(
        procedure_template_steps::table
            .filter(procedure_template_steps::parent_template_id.eq(template)),
    )
    .set(procedure_template_steps::waits_for_batch.eq(false))
    .execute(connection)?;
    update(procedure_template_steps::table.filter(procedure_template_steps::id.eq(steps[1])))
        .set(procedure_template_steps::repeated.eq(true))
        .execute(connection)?;
    insert_failure_default(connection, tenant, template)?;
    let [dried, washed] = durations;
    Ok(TimedProtocol { template, handling: handling.template, tubes, steps, dried, washed })
}

/// Rows T90, T670, T671, T672, T675 and T678.
#[test]
fn a_draft_limits_the_time_before_a_step() {
    let (mut replica, tenant, model) = lookup_replica();
    let protocol = replica
        .deliver(|connection| insert_timed_protocol(connection, &tenant, model))
        .expect("draft");
    let TimedProtocol { template, tubes, steps, dried, washed, .. } = protocol;
    let [wash, dry, weigh, store] = steps;
    for (limited, duration, message) in [
        ((weigh, store), dried, "has a time limit from a step that does not precede it"),
        ((dry, weigh), dried, "has a time limit from a step that does not precede it"),
        ((weigh, dry), tubes, "time limit takes a number of the quantity kind duration"),
    ] {
        let refused = replica
            .write(|connection| {
                insert_time_limit(connection, &tenant, template, limited, duration)?;
                publish_template(connection, &tenant, template)
            })
            .expect_err("limit of no use");
        assert_message(refused, message);
    }
    replica
        .write(|connection| {
            insert_time_limit(connection, &tenant, template, (weigh, dry), dried)?;
            insert_time_limit(connection, &tenant, template, (weigh, wash), dried)?;
            insert_time_limit(connection, &tenant, template, (store, wash), dried)
        })
        .expect("limits of a draft");
    let refused = replica
        .write(|connection| insert_time_limit(connection, &tenant, template, (weigh, dry), washed))
        .expect_err("second limit from the drying");
    assert_message(refused, "UNIQUE constraint failed");
    let from = |step: Uuid, from_step: Uuid| {
        procedure_template_step_time_limits::table
            .filter(procedure_template_step_time_limits::step_id.eq(step))
            .filter(procedure_template_step_time_limits::from_step_id.eq(from_step))
    };
    let duration = procedure_template_step_time_limits::duration_variable_id;
    replica
        .write(|connection| {
            update(from(weigh, wash)).set(duration.eq(washed)).execute(connection)?;
            diesel::delete(from(store, wash)).execute(connection)
        })
        .expect("changed limits of a draft");
    replica
        .write(|connection| publish_template(connection, &tenant, template))
        .expect("limits from two earlier steps");
    let frozen = "is not a draft, so its definition cannot change";
    let refused = replica
        .write(|connection| insert_time_limit(connection, &tenant, template, (store, wash), dried))
        .expect_err("new limit of a published template");
    assert_message(refused, frozen);
    let refused = replica
        .write(|connection| update(from(weigh, wash)).set(duration.eq(dried)).execute(connection))
        .expect_err("changed limit of a published template");
    assert_message(refused, frozen);
    let refused = replica
        .write(|connection| diesel::delete(from(weigh, wash)).execute(connection))
        .expect_err("deleted limit of a published template");
    assert_message(refused, frozen);
    let mut kept = procedure_template_step_time_limits::table
        .select((procedure_template_step_time_limits::from_step_id, duration))
        .load::<(Uuid, Uuid)>(replica.connection())
        .expect("limits");
    kept.sort_unstable();
    let mut expected = vec![(dry, dried), (wash, washed)];
    expected.sort_unstable();
    assert_eq!(kept, expected);
}

/// The whole minutes from `now` until the time of each of `tubes` at `called`
/// runs out.
fn minutes_left(
    connection: &mut SqliteConnection,
    (run, step): (Run, Uuid),
    tubes: &[Uuid],
    now: TimestampUTC,
) -> Vec<Option<i64>> {
    let instants = sample_time_limits::table
        .filter(sample_time_limits::parent_procedure_id.eq(run.id))
        .filter(sample_time_limits::step_id.eq(step))
        .select((sample_time_limits::asset_id, sample_time_limits::runs_out_at))
        .load::<(Uuid, TimestampUTC)>(connection)
        .expect("time limits");
    tubes
        .iter()
        .map(|tube| {
            let (_, instant) = instants.iter().find(|(asset, _)| asset == tube)?;
            // The view adds seconds as floating point, so the nearest minute.
            let milliseconds = instant.as_millisecond() - now.as_millisecond();
            Some((milliseconds + 30_000).div_euclid(60_000))
        })
        .collect()
}

/// Rows T198, T305, T673, T674, T675, T676 and T677.
#[test]
fn the_time_of_each_tube_runs_out() {
    let (mut replica, tenant, model) = lookup_replica();
    let now = TimestampUTC::now();
    let before =
        |minutes: u64| TimestampUTC::from(*now - std::time::Duration::from_secs(minutes * 60));
    let namespace = tenant.namespace();
    let start = |connection: &mut SqliteConnection, run: Run| {
        update(aps::procedures::table.find((namespace, run.id)))
            .set(aps::procedures::started_at.eq(before(120)))
            .execute(connection)
    };
    let (protocol, run, batch, tubes) = replica
        .deliver(|connection| {
            let protocol = insert_timed_protocol(connection, &tenant, model)?;
            let TimedProtocol { template, steps: [wash, dry, weigh, ..], .. } = protocol;
            insert_time_limit(connection, &tenant, template, (weigh, dry), protocol.dried)?;
            insert_time_limit(connection, &tenant, template, (weigh, wash), protocol.washed)?;
            publish_template(connection, &tenant, template)?;
            let run = insert_run(connection, &tenant, template, None)?;
            start(connection, run)?;
            let new = new_value(connection, &tenant, template, protocol.tubes, Reading::default())?;
            let batch = record_value(connection, &tenant, run, protocol.tubes, 1, &new)?;
            let mut tubes = Vec::new();
            for position in 1..=7 {
                let name = format!("tube {position}");
                let tube = insert_asset(connection, &tenant, model, &name)?;
                insert_element(connection, &tenant, (run, batch), Some(tube), position)?;
                tubes.push(tube);
            }
            Ok((protocol, run, batch, tubes))
        })
        .expect("run over seven tubes");
    let [wash, dry, weigh, ..] = protocol.steps;
    let handle = |connection: &mut SqliteConnection, step, tube, pass, status, minutes: u64| {
        let caller = Some((run, step));
        let sample = Some((batch, tubes[tube]));
        let handled = insert_run_over(
            connection,
            &tenant,
            protocol.handling,
            caller,
            sample,
            pass,
            "in_progress",
        )?;
        update(aps::procedures::table.find((namespace, handled.id)))
            .set((
                aps::procedures::status_id.eq(status),
                aps::procedures::started_at.eq(before(minutes)),
                aps::procedures::ended_at.eq(before(minutes)),
                aps::procedures::note.eq("The tube was handled."),
            ))
            .execute(connection)
    };
    let left =
        |replica: &mut Replica| minutes_left(replica.connection(), (run, weigh), &tubes, now);
    assert_eq!(left(&mut replica), [None; 7]);
    replica
        .deliver(|connection| {
            for (tube, minutes) in [25, 55, 25, 25, 25, 25, 25].into_iter().enumerate() {
                handle(connection, wash, tube, 1, "completed", minutes)?;
            }
            for (tube, status) in [
                (0, "completed"),
                (1, "completed"),
                (2, "completed"),
                (3, "aborted"),
                (5, "failed"),
            ] {
                handle(connection, dry, tube, 1, status, 20)?;
            }
            let sample = (tubes[6], 1, 1);
            let skipped = Outcome::Skip(Some("The tube is dry."));
            insert_decision(connection, &tenant, (run, dry), batch, sample, skipped, None)?;
            let sample = (tubes[2], 1, 1);
            let again = Outcome::Loop("again", None, None);
            insert_decision(connection, &tenant, (run, dry), batch, sample, again, None)?;
            handle(connection, dry, 2, 2, "completed", 2)?;
            let sample = (tubes[4], 1, 1);
            let lost = Outcome::Failure(true, None, Some("The tube broke."));
            insert_decision(connection, &tenant, (run, dry), batch, sample, lost, None)
        })
        .expect("washed and dried tubes");
    // The third tube counts from its second pass, and an aborted, failed or
    // skipped drying leaves the time after the washing.
    let washed = Some(35);
    let counted = [Some(10), Some(5), Some(28), washed, None, washed, washed];
    assert_eq!(left(&mut replica), counted);
    let default = |replica: &mut Replica, seconds: Option<f64>| {
        let TimedProtocol { template, dried, .. } = protocol;
        replica
            .deliver(|connection| {
                set_optional_value(connection, &tenant, template, dried, true, seconds)
            })
            .expect("default of the time after the drying");
    };
    default(&mut replica, None);
    assert_eq!(left(&mut replica), [washed, Some(5), washed, washed, None, washed, washed]);
    default(&mut replica, Some(1800.0));
    let duration = replica
        .write(|connection| record_number(connection, &tenant, run, protocol.dried, 1, 600.0))
        .expect("a shorter time after the drying");
    let counted = [Some(-10), Some(-10), Some(8), washed, None, washed, washed];
    assert_eq!(left(&mut replica), counted);

    let called = (run, weigh);
    let kept = Outcome::Failure(false, Some(true), None);
    let refused = replica
        .write(|connection| {
            let sample = (tubes[0], 1, 1);
            insert_decision(connection, &tenant, called, batch, sample, kept, None)
        })
        .expect_err("tube kept without a reason");
    assert_message(refused, "Decision override requires a reason");
    replica
        .deliver(|connection| {
            let done = Outcome::Loop("done", None, None);
            for tube in [0, 1] {
                let sample = (tubes[tube], 1, 1);
                insert_decision(connection, &tenant, (run, dry), batch, sample, done, None)?;
            }
            Ok(())
        })
        .expect("two dried tubes");
    replica
        .write(|connection| {
            let sample = (tubes[0], 1, 1);
            let failed = Outcome::Failure(true, Some(true), None);
            let decision =
                insert_decision(connection, &tenant, called, batch, sample, failed, None)?;
            insert_decision_input(connection, &tenant, run, decision, "now", &[Form::Now])?;
            let read = [Form::Stored(run, duration)];
            insert_decision_input(connection, &tenant, run, decision, "time after drying", &read)?;
            let sample = (tubes[1], 1, 1);
            let reason = Some("It was kept cold.");
            insert_decision(connection, &tenant, called, batch, sample, kept, reason)
        })
        .expect("one tube failed and one kept with a reason");
    assert_eq!(left(&mut replica), [None, Some(-10), Some(8), washed, None, washed, washed]);
    replica
        .write(|connection| {
            let sample = Some((batch, tubes[1]));
            let caller = Some((run, weigh));
            insert_run_over(
                connection,
                &tenant,
                protocol.handling,
                caller,
                sample,
                1,
                "in_progress",
            )
        })
        .expect("weighing past the limit");
    assert_eq!(left(&mut replica), [None, None, Some(8), washed, None, washed, washed]);
}

/// Row T674.
#[test]
fn a_call_sets_the_time_before_a_step() {
    let (mut replica, tenant, model) = lookup_replica();
    let now = TimestampUTC::now();
    let before =
        |minutes: u64| TimestampUTC::from(*now - std::time::Duration::from_secs(minutes * 60));
    let (protocol, run, tube) = replica
        .deliver(|connection| {
            let protocol = insert_timed_protocol(connection, &tenant, model)?;
            let TimedProtocol { template, tubes, steps: [wash, dry, weigh, ..], dried, .. } =
                protocol;
            insert_time_limit(connection, &tenant, template, (weigh, dry), dried)?;
            publish_template(connection, &tenant, template)?;
            let caller = insert_template(connection, &tenant, "call the weighing")?;
            let all = insert_asset_variable(connection, &tenant, caller, model, "tubes", true)?;
            let bound = [(tubes, all)];
            let step = insert_call(connection, &tenant, caller, template, 0, None, &bound)?;
            insert_fixed_argument(connection, &tenant, (caller, step), (template, dried), 2700.0)?;
            publish_template(connection, &tenant, caller)?;
            let tube = insert_asset(connection, &tenant, model, "tube")?;
            let outer = insert_run(connection, &tenant, caller, None)?;
            let run = insert_run(connection, &tenant, template, Some((outer, step)))?;
            let mut batch = None;
            for (held, variable) in [(outer, all), (run, tubes)] {
                update(aps::procedures::table.find((tenant.namespace(), held.id)))
                    .set(aps::procedures::started_at.eq(before(120)))
                    .execute(connection)?;
                let new =
                    new_value(connection, &tenant, held.template, variable, Reading::default())?;
                let value = record_value(connection, &tenant, held, variable, 1, &new)?;
                insert_element(connection, &tenant, (held, value), Some(tube), 1)?;
                batch = Some((value, tube));
            }
            for (step, minutes) in [(wash, 25), (dry, 20)] {
                let caller = Some((run, step));
                let handled = insert_run_over(
                    connection,
                    &tenant,
                    protocol.handling,
                    caller,
                    batch,
                    1,
                    "in_progress",
                )?;
                update(aps::procedures::table.find((tenant.namespace(), handled.id)))
                    .set((
                        aps::procedures::status_id.eq("completed"),
                        aps::procedures::started_at.eq(before(minutes)),
                        aps::procedures::ended_at.eq(before(minutes)),
                    ))
                    .execute(connection)?;
            }
            Ok((protocol, run, tube))
        })
        .expect("called protocol");
    let called = (run, protocol.steps[2]);
    // The default would be wrong while the 45 minutes are still to be recorded.
    assert_eq!(minutes_left(replica.connection(), called, &[tube], now), [None]);
    replica
        .write(|connection| record_number(connection, &tenant, run, protocol.dried, 1, 2700.0))
        .expect("the time the call set");
    assert_eq!(minutes_left(replica.connection(), called, &[tube], now), [Some(25)]);
}

/// Reverses the end `ended` of a sample in `run` as the person `user`, whose
/// rows lie in the namespace `minted`.
fn insert_reversal(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    (minted, user): (Uuid, Uuid),
    (run, ended): (Uuid, Uuid),
    reason: &str,
) -> QueryResult<usize> {
    let organization = tenant.organization();
    insert_into(aps::procedure_stop_reversals::table)
        .values((
            aps::procedure_stop_reversals::namespace_id.eq(minted),
            aps::procedure_stop_reversals::id.eq(Uuid::new_v4()),
            aps::procedure_stop_reversals::organization_namespace_id.eq(organization.namespace_id),
            aps::procedure_stop_reversals::organization_id.eq(organization.id),
            aps::procedure_stop_reversals::parent_procedure_namespace_id.eq(tenant.namespace()),
            aps::procedure_stop_reversals::parent_procedure_id.eq(run),
            aps::procedure_stop_reversals::stop_sample_namespace_id.eq(tenant.namespace()),
            aps::procedure_stop_reversals::stop_sample_id.eq(ended),
            aps::procedure_stop_reversals::reason.eq(reason),
            aps::procedure_stop_reversals::reversed_by_id.eq(user),
            aps::procedure_stop_reversals::reversed_at.eq(TimestampUTC::now()),
        ))
        .execute(connection)
}

const REFUSED_ROW: &str = "new row violates row-level security policy";

/// Makes `user` a writer of a resource the user reads.
fn raise_to_writer(replica: &mut Replica, resource: Uuid, user: Uuid) {
    replica
        .deliver(|connection| {
            update(
                aps::user_grants::table
                    .filter(aps::user_grants::resource_id.eq(resource))
                    .filter(aps::user_grants::user_id.eq(user)),
            )
            .set(aps::user_grants::role.eq(aps_authz_role::Role::Writer))
            .execute(connection)
        })
        .expect("writer grant");
}

fn block_user(replica: &mut Replica, owner: &Tenant, user: Uuid) {
    replica
        .deliver(|connection| {
            insert_into(aps::user_blocks::table)
                .values((
                    aps::user_blocks::organization_namespace_id
                        .eq(owner.organization().namespace_id),
                    aps::user_blocks::organization_id.eq(owner.organization().id),
                    aps::user_blocks::user_id.eq(user),
                ))
                .execute(connection)
        })
        .expect("block");
}

/// The masses `variable` holds that the caller reads.
fn read_masses(replica: &mut Replica, variable: Uuid) -> Vec<Option<f64>> {
    values::table
        .filter(values::declaration_id.eq(variable))
        .select(values::float_value)
        .load(replica.connection())
        .expect("masses")
}

/// Rows T392, T393, T398 and T488.
#[test]
fn a_colleague_records_in_a_shared_run() {
    let (mut replica, owner, model) = lookup_replica();
    let (colleague, stranger, run, [mass, tare, flask, stand, all], asset, number, holder) =
        replica
            .deliver(|connection| {
                let colleague = Tenant::insert(connection);
                let stranger = Tenant::insert(connection);
                let template = insert_template(connection, &owner, "weigh a flask")?;
                let mass = insert_required_number(connection, &owner, template, "mass", "output")?;
                let tare = insert_required_number(connection, &owner, template, "tare", "output")?;
                let flask =
                    insert_asset_variable(connection, &owner, template, model, "flask", false)?;
                let stand =
                    insert_asset_variable(connection, &owner, template, model, "stand", false)?;
                let all =
                    insert_asset_variable(connection, &owner, template, model, "flasks", true)?;
                publish_template(connection, &owner, template)?;
                let run = insert_run(connection, &owner, template, None)?;
                let unshared = insert_run(connection, &owner, template, None)?;
                record_number(connection, &owner, run, mass, 1, 12.0)?;
                record_number(connection, &owner, unshared, mass, 1, 13.0)?;
                let asset = insert_asset(connection, &owner, model, "flask")?;
                for shared in [template, run.id, asset] {
                    grant_reader(connection, &owner, shared, colleague.user())?;
                }
                let reading = Reading { float: Some(2.0), ..Reading::default() };
                let number = new_value(connection, &owner, template, tare, reading)?;
                let reading = Reading { model: Some(model), ..Reading::default() };
                let mut holder = new_value(connection, &owner, template, flask, reading)?;
                holder.asset = Some(asset);
                let variables = [mass, tare, flask, stand, all];
                Ok((colleague, stranger, run, variables, asset, number, holder))
            })
            .expect("two weighings, one of them shared");
    let recorder = |person: &Tenant| {
        Recorder {
            owner: &owner,
            declarer: owner.namespace(),
            namespace: person.namespace(),
            user: Some(person.user()),
            installation: None,
        }
    };
    for (person, masses) in [(&colleague, vec![Some(12.0)]), (&stranger, vec![])] {
        replica.act_as(Some(person.user()));
        assert_eq!(read_masses(&mut replica, mass), masses);
        assert_message(
            replica
                .write(|connection| record_by(connection, &recorder(person), run, tare, 1, &number))
                .expect_err("a person who does not write the run"),
            REFUSED_ROW,
        );
    }
    raise_to_writer(&mut replica, run.id, colleague.user());
    replica.act_as(Some(colleague.user()));
    for forged in [
        Recorder { namespace: owner.namespace(), ..recorder(&colleague) },
        Recorder { user: Some(owner.user()), ..recorder(&colleague) },
    ] {
        assert_message(
            replica
                .write(|connection| record_by(connection, &forged, run, tare, 1, &number))
                .expect_err("a value in the name of the founder"),
            REFUSED_ROW,
        );
    }
    replica
        .write(|connection| record_by(connection, &recorder(&colleague), run, tare, 1, &number))
        .expect("a writer of the run");
    let recorders = procedure_values::table
        .filter(procedure_values::procedure_id.eq(run.id))
        .select((procedure_values::variable_id, procedure_values::recorded_by_id))
        .load::<(Uuid, Option<Uuid>)>(replica.connection())
        .expect("recorders");
    assert_eq!(
        recorders.into_iter().collect::<HashSet<_>>(),
        HashSet::from([(mass, Some(owner.user())), (tare, Some(colleague.user()))])
    );

    let name_flask = |replica: &mut Replica| {
        replica.write(|connection| {
            record_by(connection, &recorder(&colleague), run, flask, 1, &holder)
        })
    };
    let [unnamed, batch] = replica
        .deliver(|connection| {
            let reading = Reading { model: Some(model), ..Reading::default() };
            let new = new_value(connection, &owner, run.template, stand, reading)?;
            let unnamed = record_value(connection, &owner, run, stand, 1, &new)?;
            let new = new_value(connection, &owner, run.template, all, Reading::default())?;
            Ok([unnamed, record_value(connection, &owner, run, all, 1, &new)?])
        })
        .expect("a stand known by its model and an empty batch");
    let fill_in = |replica: &mut Replica| {
        replica.write(|connection| name_asset(connection, &owner, run, unnamed, asset))
    };
    let add = |replica: &mut Replica| {
        let minted = colleague.namespace();
        replica.write(|connection| {
            insert_element_in(connection, &owner, minted, (run, batch), Some(asset), 1)
        })
    };
    for refused in [
        name_flask(&mut replica).map(drop),
        fill_in(&mut replica).map(drop),
        add(&mut replica).map(drop),
    ] {
        assert_message(refused.expect_err("a flask the colleague only reads"), REFUSED_ROW);
    }
    raise_to_writer(&mut replica, asset, colleague.user());
    name_flask(&mut replica).expect("a flask the colleague writes");
    fill_in(&mut replica).expect("the stand named later");
    assert_eq!(
        values::table
            .filter(values::id.eq(unnamed))
            .select(values::bound_asset_id)
            .first::<Option<Uuid>>(replica.connection())
            .expect("stand"),
        Some(asset)
    );
    add(&mut replica).expect("the flask in the batch");
}

/// Starts a run of a template of `owner` in the organization of `laboratory`.
fn insert_laboratory_run(
    connection: &mut SqliteConnection,
    laboratory: &Tenant,
    owner: &Tenant,
    template: Uuid,
) -> QueryResult<Run> {
    let run = Run { id: Uuid::new_v4(), template };
    let namespace = laboratory.namespace();
    let organization = laboratory.organization();
    insert_resource(connection, laboratory, run.id)?;
    insert_into(aps::procedures::table)
        .values((
            aps::procedures::namespace_id.eq(namespace),
            aps::procedures::id.eq(run.id),
            aps::procedures::organization_namespace_id.eq(organization.namespace_id),
            aps::procedures::organization_id.eq(organization.id),
            aps::procedures::project_namespace_id.eq(laboratory.project().namespace_id),
            aps::procedures::project_id.eq(laboratory.project().id),
            aps::procedures::table_name_id.eq(TableKind::Procedures),
            aps::procedures::procedure_template_namespace_id.eq(owner.namespace()),
            aps::procedures::procedure_template_id.eq(template),
            aps::procedures::root_procedure_namespace_id.eq(namespace),
            aps::procedures::root_procedure_id.eq(run.id),
            aps::procedures::status_id.eq("in_progress"),
            aps::procedures::started_at.eq(TimestampUTC::now()),
            aps::procedures::performed_by_id.eq(laboratory.user()),
        ))
        .execute(connection)?;
    Ok(run)
}

/// Rows T394 and T395.
#[test]
fn a_laboratory_runs_a_shared_template() {
    let (mut replica, owner, model) = lookup_replica();
    let (laboratory, shared, unshared, [mass, design], number, [named, unread]) = replica
        .deliver(|connection| {
            let laboratory = Tenant::insert(connection);
            let shared = insert_template(connection, &owner, "weigh a flask")?;
            let mass = insert_required_number(connection, &owner, shared, "mass", "output")?;
            let design = insert_declaration(
                connection,
                &owner,
                shared,
                TableKind::ProcedureTemplateVariables,
                "asset_model",
                ValueStorage::AssetModel,
                Some((&owner, model)),
            )?;
            insert_variable_row(connection, &owner, shared, design, "design")?;
            let unshared = insert_template(connection, &owner, "weigh in secret")?;
            for template in [shared, unshared] {
                publish_template(connection, &owner, template)?;
            }
            let descendant = insert_model(connection, &owner, "secret flask", Some(model))?;
            insert_ancestor(connection, &owner, model, model, None)?;
            insert_ancestor(connection, &owner, descendant, descendant, None)?;
            insert_ancestor(connection, &owner, descendant, model, Some(model))?;
            grant_reader(connection, &owner, shared, laboratory.user())?;
            let reading = Reading { float: Some(14.0), ..Reading::default() };
            let number = new_value(connection, &owner, shared, mass, reading)?;
            let mut design_of = |model| {
                let reading = Reading { model: Some(model), ..Reading::default() };
                new_value(connection, &owner, shared, design, reading)
            };
            let designs = [design_of(model)?, design_of(descendant)?];
            Ok((laboratory, shared, unshared, [mass, design], number, designs))
        })
        .expect("a template shared with a laboratory");
    replica.act_as(Some(laboratory.user()));
    assert_message(
        replica
            .write(|connection| {
                insert_laboratory_run(connection, &laboratory, &owner, unshared).map(|run| run.id)
            })
            .expect_err("a template the laboratory does not read"),
        REFUSED_ROW,
    );
    let recorder = Recorder {
        owner: &laboratory,
        declarer: owner.namespace(),
        namespace: laboratory.namespace(),
        user: Some(laboratory.user()),
        installation: None,
    };
    let run = replica
        .write(|connection| {
            let run = insert_laboratory_run(connection, &laboratory, &owner, shared)?;
            record_by(connection, &recorder, run, mass, 1, &number)?;
            Ok(run)
        })
        .expect("a mass the shared template declares");
    assert_eq!(read_masses(&mut replica, mass), [Some(14.0)]);
    assert_message(
        replica
            .write(|connection| record_by(connection, &recorder, run, design, 1, &unread))
            .expect_err("a model the laboratory does not read"),
        REFUSED_ROW,
    );
    replica
        .write(|connection| record_by(connection, &recorder, run, design, 1, &named))
        .expect("the model the shared template names");
}

/// Rows T399 and T494.
#[test]
fn a_shared_template_or_run_opens_what_it_names() {
    let (mut replica, owner, model) = lookup_replica();
    let (reader, parent, child, run, design, descendant) = replica
        .deliver(|connection| {
            let reader = Tenant::insert(connection);
            let child = insert_template(connection, &owner, "weigh")?;
            let amount = insert_required_number(connection, &owner, child, "amount", "input")?;
            let design = insert_declaration(
                connection,
                &owner,
                child,
                TableKind::ProcedureTemplateVariables,
                "asset_model",
                ValueStorage::AssetModel,
                Some((&owner, model)),
            )?;
            insert_variable_row(connection, &owner, child, design, "design")?;
            publish_template(connection, &owner, child)?;
            let parent = insert_template(connection, &owner, "prepare")?;
            let step = insert_call(connection, &owner, parent, child, 0, None, &[])?;
            insert_fixed_argument(connection, &owner, (parent, step), (child, amount), 20.0)?;
            publish_template(connection, &owner, parent)?;
            let descendant = insert_model(connection, &owner, "flask", Some(model))?;
            insert_ancestor(connection, &owner, model, model, None)?;
            insert_ancestor(connection, &owner, descendant, descendant, None)?;
            insert_ancestor(connection, &owner, descendant, model, Some(model))?;
            let run = insert_run(connection, &owner, child, None)?;
            Ok((reader, parent, child, run, design, descendant))
        })
        .expect("a template calling another with a fixed amount");
    let opened = |replica: &mut Replica| {
        let fixed = procedure_template_argument_values::table
            .filter(procedure_template_argument_values::parent_template_id.eq(parent))
            .count()
            .get_result::<i64>(replica.connection())
            .expect("fixed arguments");
        let variables = procedure_template_variables::table
            .filter(procedure_template_variables::procedure_template_id.eq(child))
            .count()
            .get_result::<i64>(replica.connection())
            .expect("variables of the called template");
        let mut read = |model| {
            asset_models::table
                .filter(asset_models::id.eq(model))
                .count()
                .get_result::<i64>(replica.connection())
                .expect("models")
        };
        (fixed, variables, read(model), read(descendant))
    };
    replica.act_as(Some(reader.user()));
    assert_eq!(opened(&mut replica), (0, 0, 0, 0));
    replica
        .deliver(|connection| grant_reader(connection, &owner, parent, reader.user()))
        .expect("share the calling template");
    assert_eq!(opened(&mut replica), (1, 2, 1, 0));
    replica
        .deliver(|connection| {
            let reading = Reading { model: Some(descendant), ..Reading::default() };
            let new = new_value(connection, &owner, child, design, reading)?;
            record_value(connection, &owner, run, design, 1, &new)?;
            grant_reader(connection, &owner, run.id, reader.user())
        })
        .expect("share a run that names the flask");
    assert_eq!(opened(&mut replica), (1, 2, 1, 1));
    block_user(&mut replica, &owner, reader.user());
    assert_eq!(opened(&mut replica), (0, 0, 0, 0));
}

/// Inherits the asset of `parent` into `child`, as a person whose rows lie in
/// the namespace `minted`.
fn insert_inheritance(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    minted: Uuid,
    (run, value): (Run, Uuid),
    (parent_run, parent): (Run, Uuid),
) -> QueryResult<usize> {
    let namespace = tenant.namespace();
    let organization = tenant.organization();
    insert_into(aps::asset_value_inheritances::table)
        .values((
            aps::asset_value_inheritances::namespace_id.eq(minted),
            aps::asset_value_inheritances::id.eq(Uuid::new_v4()),
            aps::asset_value_inheritances::organization_namespace_id.eq(organization.namespace_id),
            aps::asset_value_inheritances::organization_id.eq(organization.id),
            aps::asset_value_inheritances::value_namespace_id.eq(namespace),
            aps::asset_value_inheritances::value_id.eq(value),
            aps::asset_value_inheritances::resource_namespace_id.eq(namespace),
            aps::asset_value_inheritances::resource_id.eq(run.id),
            aps::asset_value_inheritances::parent_value_namespace_id.eq(namespace),
            aps::asset_value_inheritances::parent_value_id.eq(parent),
            aps::asset_value_inheritances::parent_resource_namespace_id.eq(namespace),
            aps::asset_value_inheritances::parent_resource_id.eq(parent_run.id),
        ))
        .execute(connection)
}

/// Row T489.
#[test]
fn an_inheritance_reads_the_run_it_inherits_from() {
    let (mut replica, owner, model) = lookup_replica();
    let (colleague, held, inherited) = replica
        .deliver(|connection| {
            let colleague = Tenant::insert(connection);
            let weigh = insert_weighing(connection, &owner, model, "weigh", false)?;
            let caller = insert_template(connection, &owner, "prepare")?;
            let tube = insert_asset_variable(connection, &owner, caller, model, "tube", false)?;
            let bindings = [(weigh.tube, tube)];
            let step = insert_call(connection, &owner, caller, weigh.template, 0, None, &bindings)?;
            publish_template(connection, &owner, caller)?;
            let asset = insert_asset(connection, &owner, model, "tube")?;
            let parent = insert_run(connection, &owner, caller, None)?;
            let inherited = hold_asset(connection, &owner, parent, tube, (model, asset))?;
            let child = insert_run(connection, &owner, weigh.template, Some((parent, step)))?;
            let held = hold_asset(connection, &owner, child, weigh.tube, (model, asset))?;
            for template in [caller, weigh.template] {
                grant_reader(connection, &owner, template, colleague.user())?;
            }
            let writer = aps_authz_role::Role::Writer;
            grant(connection, &owner, child.id, colleague.user(), writer)?;
            Ok((colleague, (child, held), (parent, inherited)))
        })
        .expect("a weighing shared without its caller");
    replica.act_as(Some(colleague.user()));
    let inherit = |replica: &mut Replica| {
        replica.write(|connection| {
            insert_inheritance(connection, &owner, colleague.namespace(), held, inherited)
        })
    };
    assert_message(inherit(&mut replica).expect_err("a caller nobody shared"), REFUSED_ROW);
    replica
        .deliver(|connection| grant_reader(connection, &owner, inherited.0.id, colleague.user()))
        .expect("share the caller");
    inherit(&mut replica).expect("the tube of a readable caller");
}

/// Rows T490, T491, T492 and T682.
#[test]
fn a_binding_reads_its_source_once() {
    let (mut replica, owner, model) = lookup_replica();
    let (colleague, limit, source, mass) = replica
        .deliver(|connection| {
            let colleague = Tenant::insert(connection);
            let weigh = insert_weighing(connection, &owner, model, "weigh", false)?;
            let template = insert_template(connection, &owner, "follow up")?;
            let limit = insert_required_number(connection, &owner, template, "limit", "input")?;
            publish_template(connection, &owner, template)?;
            let run = insert_run(connection, &owner, template, None)?;
            let weighed = insert_run(connection, &owner, weigh.template, None)?;
            let mass = record_number(connection, &owner, weighed, weigh.mass, 1, 20.0)?;
            let reading = Reading { model: Some(model), ..Reading::default() };
            let new = new_value(connection, &owner, weigh.template, weigh.tube, reading)?;
            record_value(connection, &owner, weighed, weigh.tube, 1, &new)?;
            complete_run(connection, &owner, weighed)?;
            for shared in [template, weigh.template] {
                grant_reader(connection, &owner, shared, colleague.user())?;
            }
            let writer = aps_authz_role::Role::Writer;
            grant(connection, &owner, run.id, colleague.user(), writer)?;
            Ok((colleague, (run, limit), (weighed, weigh.mass), mass))
        })
        .expect("a follow-up shared without the weighing");
    replica.act_as(Some(colleague.user()));
    let binder = (colleague.namespace(), colleague.user());
    let bind = |replica: &mut Replica| {
        replica.write(|connection| bind_value_as(connection, &owner, binder, limit, source, 1))
    };
    assert_message(
        bind(&mut replica).expect_err("a run the binder does not read"),
        "Bound value needs a completed run of another root procedure",
    );
    replica
        .deliver(|connection| grant_reader(connection, &owner, source.0.id, colleague.user()))
        .expect("share the weighing");
    bind(&mut replica).expect("a mass of a readable run");
    replica
        .deliver(|connection| {
            diesel::delete(
                aps::user_grants::table
                    .filter(aps::user_grants::resource_id.eq(source.0.id))
                    .filter(aps::user_grants::user_id.eq(colleague.user())),
            )
            .execute(connection)
        })
        .expect("take the weighing back");
    assert_eq!(
        aps::procedures::table
            .filter(aps::procedures::id.eq(source.0.id))
            .count()
            .get_result::<i64>(replica.connection())
            .expect("weighing"),
        0
    );
    assert_eq!(
        read_frame(&mut replica, limit.0, limit.1),
        HashSet::from([(mass, Some(source.0.id))])
    );
    let corrected = replica
        .deliver(|connection| {
            correct_number(connection, &owner, source.0, source.1, 2, 21.0, false)
        })
        .expect("correction of the weighing");
    assert_eq!(
        read_frame(&mut replica, limit.0, limit.1),
        HashSet::from([(mass, Some(source.0.id)), (corrected, Some(source.0.id))])
    );
    let read = values::table
        .filter(values::resource_id.eq(source.0.id))
        .select(values::id)
        .load::<Uuid>(replica.connection())
        .expect("values of the weighing");
    assert_eq!(read.into_iter().collect::<HashSet<_>>(), HashSet::from([mass, corrected]));
}

/// Rows T373 and T396.
#[test]
fn a_hidden_run_changes_no_origin_answer() {
    let (mut replica, owner, model) = lookup_replica();
    let (colleague, run) = replica
        .deliver(|connection| {
            let colleague = Tenant::insert(connection);
            let irradiate = insert_template(connection, &owner, "irradiate")?;
            let treated =
                insert_asset_variable(connection, &owner, irradiate, model, "treated", false)?;
            let culture = insert_template(connection, &owner, "culture")?;
            let sample =
                insert_asset_variable(connection, &owner, culture, model, "sample", false)?;
            let requirement = Requirement {
                template: culture,
                input: (sample, "asset"),
                owner: &owner,
                required: (irradiate, treated),
                presence: "forbidden",
                through_sources: false,
                maximum_age: None,
                hidden: None,
            };
            insert_requirement(connection, &owner, requirement)?;
            for template in [irradiate, culture] {
                publish_template(connection, &owner, template)?;
                grant_reader(connection, &owner, template, colleague.user())?;
            }
            let tube = insert_asset(connection, &owner, model, "tube")?;
            let irradiation = insert_run(connection, &owner, irradiate, None)?;
            hold_asset(connection, &owner, irradiation, treated, (model, tube))?;
            complete_run(connection, &owner, irradiation)?;
            let organization = owner.organization();
            let elsewhere = Uuid::new_v4();
            insert_into(resources::table)
                .values((
                    resources::namespace_id.eq(owner.namespace()),
                    resources::id.eq(elsewhere),
                    resources::organization_namespace_id.eq(organization.namespace_id),
                    resources::organization_id.eq(organization.id),
                    resources::parent_namespace_id.eq(organization.namespace_id),
                    resources::parent_id.eq(organization.id),
                    resources::parent_kind.eq(ResourceKind::Organization),
                    resources::kind.eq(ResourceKind::Project),
                ))
                .execute(connection)?;
            update(resources::table.find((owner.namespace(), irradiation.id)))
                .set(resources::parent_id.eq(elsewhere))
                .execute(connection)?;
            update(aps::procedures::table.find((owner.namespace(), irradiation.id)))
                .set(aps::procedures::project_id.eq(elsewhere))
                .execute(connection)?;
            let run = insert_run(connection, &owner, culture, None)?;
            hold_asset(connection, &owner, run, sample, (model, tube))?;
            let writer = aps_authz_role::Role::Writer;
            for shared in [run.id, owner.project().id] {
                grant(connection, &owner, shared, colleague.user(), writer)?;
            }
            Ok((colleague, run))
        })
        .expect("a culture of an irradiated tube");
    assert_message(
        replica
            .write(|connection| complete_run(connection, &owner, run))
            .expect_err("the founder reads the irradiation"),
        MISSED_ORIGIN,
    );
    replica
        .deliver(|connection| {
            update(aps::procedures::table.find((owner.namespace(), run.id)))
                .set(aps::procedures::performed_by_id.eq(colleague.user()))
                .execute(connection)
        })
        .expect("the colleague takes the culture over");
    replica.act_as(Some(colleague.user()));
    replica
        .write(|connection| complete_run(connection, &owner, run))
        .expect("the colleague does not");
    assert_eq!(
        aps::procedures::table
            .select(aps::procedures::id)
            .load::<Uuid>(replica.connection())
            .expect("runs the colleague reads"),
        [run.id]
    );
    assert_eq!(
        aps::procedures::table
            .find((owner.namespace(), run.id))
            .select(aps::procedures::status_id)
            .first::<String>(replica.connection())
            .expect("status"),
        "completed"
    );
}

/// Row T397.
#[test]
fn a_writer_of_the_run_reverses_an_end() {
    let mut day = EndedRun::new();
    let (run, dry) = (day.run, day.steps[DRY]);
    let weighing = day.handle(WEIGH, 0, "in_progress").expect("weighing");
    day.close(weighing, "completed", None).expect("weighed tube");
    let stop = day.end(dry, "The oven broke.").expect("end of the drying");
    let ended = day.end_tube(stop, 0, 1).expect("ended tube");
    let EndedRun { replica, tenant, .. } = &mut day;
    let colleague = replica
        .deliver(|connection| {
            let colleague = Tenant::insert(connection);
            for shared in [run.id, run.template] {
                grant_reader(connection, tenant, shared, colleague.user())?;
            }
            Ok(colleague)
        })
        .expect("a colleague who reads the day");
    replica.act_as(Some(colleague.user()));
    let person = (colleague.namespace(), colleague.user());
    let reverse = |replica: &mut Replica| {
        replica.write(|connection| {
            insert_reversal(connection, tenant, person, (run.id, ended), "The oven works again.")
        })
    };
    assert_message(reverse(replica).expect_err("a reader of the day"), REFUSED_ROW);
    raise_to_writer(replica, run.id, colleague.user());
    reverse(replica).expect("a writer of the day");
}

/// Rows T493 and T495.
#[test]
fn a_reader_of_a_run_reads_its_child_runs_alone() {
    let mut batch = BatchRun::new(3);
    batch.weigh([0]);
    let BatchRun { replica, tenant, run, batch: held_tubes, weigh, tubes, .. } = &mut batch;
    let (run, held_tubes, weigh, tubes) = (*run, *held_tubes, *weigh, tubes.as_slice());
    let founded = situations(replica.connection(), (run, weigh.step), tubes);
    let (reader, other) = replica
        .deliver(|connection| {
            let reader = Tenant::insert(connection);
            let all = values::table
                .filter(values::resource_id.eq(run.id))
                .select(values::declaration_id)
                .first::<Uuid>(connection)?;
            let other = insert_run(connection, tenant, run.template, None)?;
            let new = new_value(connection, tenant, run.template, all, Reading::default())?;
            let held = record_value(connection, tenant, other, all, 1, &new)?;
            insert_element(connection, tenant, (other, held), Some(tubes[1]), 1)?;
            let caller = Some((other, weigh.step));
            let sample = Some((held, tubes[1]));
            insert_run_over(connection, tenant, weigh.template, caller, sample, 1, "in_progress")?;
            for shared in [run.id, run.template, tubes[1]] {
                grant_reader(connection, tenant, shared, reader.user())?;
            }
            Ok((reader, other))
        })
        .expect("a second run nobody shared");
    replica.act_as(Some(reader.user()));
    assert_eq!(situations(replica.connection(), (run, weigh.step), tubes), founded);
    let runs = |replica: &mut Replica| {
        aps::procedures::table
            .select((aps::procedures::id, aps::procedures::parent_procedure_id))
            .load::<(Uuid, Option<Uuid>)>(replica.connection())
            .expect("runs")
            .into_iter()
            .map(|(id, parent)| parent.unwrap_or(id))
            .collect::<Vec<_>>()
    };
    assert_eq!(runs(replica), [run.id, run.id]);
    let framed = sample_step_states::table
        .select(sample_step_states::parent_procedure_id)
        .load::<Uuid>(replica.connection())
        .expect("situations")
        .into_iter()
        .collect::<HashSet<_>>();
    assert_eq!(framed, HashSet::from([run.id]));
    let read = frame_values::table
        .select(frame_values::procedure_id)
        .load::<Uuid>(replica.connection())
        .expect("frames");
    assert!(read.contains(&run.id) && !read.contains(&other.id));
    raise_to_writer(replica, run.id, reader.user());
    let ready = (tubes[1], 1, 1);
    let kept = Outcome::Failure(false, Some(true), None);
    for (person, minted) in
        [(tenant.user(), tenant.namespace()), (reader.user(), reader.namespace())]
    {
        replica.act_as(Some(person));
        let decider = Decider { tenant, minted, user: Some(person), installation: None };
        let step = (run, weigh.step);
        assert_message(
            replica
                .write(|connection| {
                    insert_decision_by(connection, &decider, step, held_tubes, ready, kept, None)
                })
                .expect_err("tube kept without a reason"),
            "Decision override requires a reason",
        );
    }
    let decider = Decider {
        tenant,
        minted: reader.namespace(),
        user: Some(reader.user()),
        installation: None,
    };
    replica
        .write(|connection| {
            let skipped = Outcome::Skip(Some("The tube is empty."));
            let step = (run, weigh.step);
            insert_decision_by(connection, &decider, step, held_tubes, ready, skipped, None)
        })
        .expect("a skip that a run hidden from the writer leaves alone");
    block_user(replica, tenant, reader.user());
    assert!(runs(replica).is_empty());
}

/// Calls `function` in `template` over `arguments`, as the value of `result`
/// or as a constraint.
fn insert_function_call(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    template: Uuid,
    result: Option<(Uuid, &str)>,
    function: &str,
    arguments: &[Uuid],
) -> QueryResult<()> {
    let Some((variable, result_kind)) = result else {
        return insert_constraint(connection, tenant, template, function, arguments);
    };
    insert_derivation(connection, tenant, template, variable, function, arguments)?;
    update(
        procedure_template_derived_variables::table
            .filter(procedure_template_derived_variables::variable_id.eq(variable)),
    )
    .set(procedure_template_derived_variables::result_kind_id.eq(result_kind))
    .execute(connection)?;
    Ok(())
}

/// Requires of `template` that `function` holds over the variables
/// `arguments`.
fn insert_constraint(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    template: Uuid,
    function: &str,
    arguments: &[Uuid],
) -> QueryResult<()> {
    use aps::{procedure_template_constraint_arguments, procedure_template_constraints};

    let constraint = Uuid::new_v4();
    let namespace = tenant.namespace();
    let organization = tenant.organization();
    insert_into(procedure_template_constraints::table)
        .values((
            procedure_template_constraints::namespace_id.eq(namespace),
            procedure_template_constraints::id.eq(constraint),
            procedure_template_constraints::organization_namespace_id.eq(organization.namespace_id),
            procedure_template_constraints::organization_id.eq(organization.id),
            procedure_template_constraints::procedure_template_namespace_id.eq(namespace),
            procedure_template_constraints::procedure_template_id.eq(template),
            procedure_template_constraints::catalog_function_id.eq(function),
        ))
        .execute(connection)?;
    for (position, argument) in (1_i32..).zip(arguments) {
        insert_into(procedure_template_constraint_arguments::table)
            .values((
                procedure_template_constraint_arguments::namespace_id.eq(namespace),
                procedure_template_constraint_arguments::id.eq(Uuid::new_v4()),
                procedure_template_constraint_arguments::organization_namespace_id
                    .eq(organization.namespace_id),
                procedure_template_constraint_arguments::organization_id.eq(organization.id),
                procedure_template_constraint_arguments::procedure_template_namespace_id
                    .eq(namespace),
                procedure_template_constraint_arguments::procedure_template_id.eq(template),
                procedure_template_constraint_arguments::constraint_namespace_id.eq(namespace),
                procedure_template_constraint_arguments::constraint_id.eq(constraint),
                procedure_template_constraint_arguments::position.eq(position),
                procedure_template_constraint_arguments::variable_namespace_id.eq(namespace),
                procedure_template_constraint_arguments::variable_id.eq(*argument),
                procedure_template_constraint_arguments::fixed.eq(false),
            ))
            .execute(connection)?;
    }
    Ok(())
}

/// The variables of a template calling a function, each with its unit and its
/// quantity kind. `input` is an input, and every other one a local.
const QUANTITIES: [(&str, &str, Option<&str>); 20] = [
    ("grams", "g", Some("mass")),
    ("milligrams", "mg", Some("mass")),
    ("celsius", "Cel", Some("temperature")),
    ("kelvin", "K", Some("temperature")),
    ("millilitres", "mL", Some("volume")),
    ("microlitres", "uL", Some("volume")),
    ("fahrenheit", "[degF]", None),
    ("acidity", "[pH]", None),
    ("count", "1", None),
    ("centimetres", "cm", Some("length")),
    ("millimetres", "mm", Some("length")),
    ("area", "cm2", None),
    ("frequency", "/s", Some("frequency")),
    ("dose rate", "/s", Some("dose_rate")),
    ("slow dose rate", "/min", Some("dose_rate")),
    ("mass", "g", Some("mass")),
    ("volume", "mL", Some("volume")),
    ("total dose rate", "/s", Some("dose_rate")),
    ("temperature", "K", Some("temperature")),
    ("input", "mg", Some("mass")),
];

/// A call of a function over variables named by `QUANTITIES`, by `flask`,
/// `other flask`, `is dry` or by `weighed`, the mass a `for each` binds.
#[derive(Debug)]
enum Call<'a> {
    Constraint(&'a str, &'a [&'a str]),
    Derived(&'a str, &'a str, &'a [&'a str]),
}

/// Publishes a template making `call`.
fn publish_call(
    replica: &mut Replica,
    tenant: &Tenant,
    model: Uuid,
    weigh: &Weighing,
    call: &Call<'_>,
) -> QueryResult<usize> {
    let template = replica.deliver(|connection| {
        let template = insert_template(connection, tenant, &format!("compute {}", Uuid::new_v4()))?;
        let mut variables = std::collections::HashMap::new();
        for (name, unit, quantity) in QUANTITIES {
            let direction = if name == "input" { "input" } else { "local" };
            let variable =
                insert_number_variable(connection, tenant, template, name, direction, MILLIGRAMS)?;
            let code = quantity
                .map(|quantity| {
                    aps::quantity_kinds::table
                        .find(quantity)
                        .select(aps::quantity_kinds::ucum_code)
                        .first::<String>(connection)
                })
                .transpose()?;
            update(value_declarations::table.find((
                tenant.namespace(),
                template,
                tenant.namespace(),
                variable,
            )))
            .set((
                value_declarations::quantity_kind_id.eq(quantity),
                value_declarations::ucum_code.eq(code),
                value_declarations::unit.eq(unit),
            ))
            .execute(connection)?;
            variables.insert(name, variable);
        }
        for name in ["flask", "other flask"] {
            variables.insert(
                name,
                insert_asset_variable(connection, tenant, template, model, name, false)?,
            );
        }
        let dry = insert_variable(
            connection,
            tenant,
            template,
            "is dry",
            "boolean",
            ValueStorage::Boolean,
        )?;
        set_direction(connection, tenant, template, dry, "local")?;
        variables.insert("is dry", dry);
        let tubes = insert_asset_variable(connection, tenant, template, model, "tubes", true)?;
        let weighed =
            insert_number_variable(connection, tenant, template, "weighed", "local", MILLIGRAMS)?;
        variables.insert("weighed", weighed);
        insert_call(
            connection,
            tenant,
            template,
            weigh.template,
            0,
            Some(tubes),
            &[(weigh.tube, tubes), (weigh.mass, weighed)],
        )?;
        insert_failure_default(connection, tenant, template)?;
        let (result, function, arguments) = match call {
            Call::Constraint(function, arguments) => (None, function, arguments),
            Call::Derived(result, function, arguments) => {
                let kind = if *result == "is dry" { "boolean" } else { "number" };
                (Some((variables[result], kind)), function, arguments)
            }
        };
        let arguments = arguments.iter().map(|name| variables[name]).collect::<Vec<_>>();
        insert_function_call(connection, tenant, template, result, function, &arguments)?;
        Ok(template)
    })?;
    replica.write(|connection| publish_template(connection, tenant, template))
}

/// A published weighing and the named kind of the dose rates.
fn replica_with_calls() -> (Replica, Tenant, Uuid, Weighing) {
    let (mut replica, tenant, model) = lookup_replica();
    let weigh = replica
        .deliver(|connection| {
            insert_into(aps::quantity_kinds::table)
                .values((
                    aps::quantity_kinds::id.eq("dose_rate"),
                    aps::quantity_kinds::unit_symbol.eq("1/s"),
                    aps::quantity_kinds::ucum_code.eq("/s"),
                ))
                .execute(connection)?;
            insert_weighing(connection, &tenant, model, "weigh", false)
        })
        .expect("weighing");
    (replica, tenant, model, weigh)
}

/// A device publishes a template whose calls fit their functions.
///
/// Rows T325, T326, T327, T328, T329, T330, T472, T618, T619, T620, T621, T622
/// and T640.
#[test]
fn fitting_function_calls_are_published() {
    let (mut replica, tenant, model, weigh) = replica_with_calls();
    for call in [
        Call::Constraint("same_asset", &["flask", "other flask"]),
        Call::Derived("mass", "mean_of", &["weighed"]),
        Call::Derived("mass", "sum", &["grams", "milligrams"]),
        Call::Derived("area", "product", &["centimetres", "millimetres"]),
        Call::Constraint("at_least", &["celsius", "kelvin"]),
        Call::Constraint("at_most", &["celsius", "kelvin"]),
        Call::Constraint("equals", &["celsius", "kelvin"]),
        Call::Constraint("within_capacity", &["millilitres", "flask"]),
        Call::Derived("mass", "product", &["grams", "count"]),
        Call::Derived("total dose rate", "sum", &["dose rate", "slow dose rate"]),
        Call::Derived("volume", "sum", &["millilitres", "microlitres"]),
    ] {
        if let Err(error) = publish_call(&mut replica, &tenant, model, &weigh, &call) {
            panic!("{call:?}: {error}");
        }
    }
}

/// A device refuses a call over arguments or for a result its function does
/// not take.
///
/// Rows T325, T326, T327, T328, T329 and T330.
#[test]
fn misfitting_function_calls_are_refused() {
    let (mut replica, tenant, model, weigh) = replica_with_calls();
    let result = "function has incompatible result or use";
    let argument = "function argument is incompatible";
    for (call, expected) in [
        (Call::Constraint("mean_of", &["weighed"]), result),
        (Call::Derived("is dry", "at_least", &["grams", "milligrams"]), result),
        (Call::Derived("is dry", "sum", &["grams", "milligrams"]), result),
        (
            Call::Derived("input", "sum", &["grams", "milligrams"]),
            "derived variable cannot be an input",
        ),
        (Call::Constraint("same_asset", &["flask", "milligrams"]), argument),
        (Call::Derived("mass", "sum", &["grams", "is dry"]), argument),
        (Call::Derived("mass", "sum", &["grams"]), argument),
        (Call::Constraint("same_asset", &["flask", "other flask", "flask"]), argument),
        (Call::Derived("mass", "sum", &["grams", "milligrams", "milligrams"]), argument),
        (
            Call::Derived("mass", "mean_of", &["grams"]),
            "aggregate argument is not a for each output",
        ),
    ] {
        match publish_call(&mut replica, &tenant, model, &weigh, &call) {
            Err(error) => assert_message(error, expected),
            Ok(_) => panic!("{call:?} is published"),
        }
    }
}

/// A device refuses a call whose units break the rule of the function.
///
/// Rows T472, T618, T619, T620, T621, T622 and T640.
#[test]
fn function_calls_over_incompatible_units_are_refused() {
    let (mut replica, tenant, model, weigh) = replica_with_calls();
    for call in [
        Call::Derived("mass", "sum", &["grams", "millilitres"]),
        Call::Derived("volume", "sum", &["grams", "milligrams"]),
        Call::Constraint("at_least", &["celsius", "grams"]),
        Call::Constraint("at_most", &["celsius", "grams"]),
        Call::Constraint("equals", &["celsius", "grams"]),
        Call::Constraint("within_capacity", &["grams", "flask"]),
        Call::Derived("volume", "mean_of", &["weighed"]),
        Call::Derived("mass", "product", &["grams", "celsius"]),
        Call::Derived("mass", "product", &["grams", "acidity"]),
        Call::Derived("mass", "product", &["centimetres", "millimetres"]),
        Call::Derived("total dose rate", "sum", &["dose rate", "frequency"]),
        Call::Derived("temperature", "sum", &["celsius", "kelvin"]),
        Call::Derived("temperature", "sum", &["kelvin", "celsius"]),
        Call::Derived("temperature", "sum", &["fahrenheit", "fahrenheit"]),
        Call::Derived("temperature", "sum", &["acidity", "acidity"]),
    ] {
        match publish_call(&mut replica, &tenant, model, &weigh, &call) {
            Err(error) => assert_message(error, "function argument units are incompatible"),
            Ok(_) => panic!("{call:?} is published"),
        }
    }
}

/// A device compares a required weight in `mg` with a variable in `g` and
/// refuses one in `K`.
///
/// Row T623.
#[test]
fn origin_conditions_follow_the_unit_rules() {
    let (mut replica, tenant, model) = lookup_replica();
    let origin = replica
        .deliver(|connection| {
            let origin = insert_origin(connection, &tenant, model)?;
            let requirement =
                insert_requirement(connection, &tenant, weight_requirement(&tenant, &origin))?;
            let condition =
                insert_condition(connection, &tenant, &origin, requirement, "at_least")?;
            for (position, sources) in
                [(1, (Some(origin.weight), None)), (2, (None, Some(origin.corrected)))]
            {
                insert_condition_argument(
                    connection, &tenant, &origin, condition, position, sources,
                )?;
            }
            publish_template(connection, &tenant, origin.required)?;
            Ok(origin)
        })
        .expect("requirement on a weight");
    let mut publish = |unit| {
        replica
            .deliver(|connection| {
                set_unit(connection, &tenant, origin.requiring, origin.corrected, unit)
            })
            .expect("unit of the requiring variable");
        replica.write(|connection| publish_template(connection, &tenant, origin.requiring))
    };
    assert_message(
        publish(("temperature", "K", "K")).expect_err("a weight compared with a temperature"),
        "function argument units are incompatible",
    );
    publish(("mass", "kg", "g")).expect("a weight compared with a mass in another unit");
}

/// A device completes a run over an asset of the chosen model, and refuses one
/// over an asset of another.
///
/// Row T334.
#[test]
fn a_broken_constraint_stops_the_completion_of_a_run() {
    let (mut replica, tenant, model) = lookup_replica();
    let (template, [tube, design], [chosen, other], assets) = replica
        .deliver(|connection| {
            let chosen = insert_model(connection, &tenant, "small tube", Some(model))?;
            let other = insert_model(connection, &tenant, "amber tube", Some(model))?;
            insert_ancestor(connection, &tenant, model, model, None)?;
            for descendant in [chosen, other] {
                insert_ancestor(connection, &tenant, descendant, descendant, None)?;
                insert_ancestor(connection, &tenant, descendant, model, Some(model))?;
            }
            let template = insert_template(connection, &tenant, "keep to the design")?;
            let tube = insert_asset_variable(connection, &tenant, template, model, "tube", false)?;
            let design = insert_declaration(
                connection,
                &tenant,
                template,
                TableKind::ProcedureTemplateVariables,
                "asset_model",
                ValueStorage::AssetModel,
                Some((&tenant, model)),
            )?;
            insert_variable_row(connection, &tenant, template, design, "design")?;
            insert_constraint(connection, &tenant, template, "descends_from", &[tube, design])?;
            publish_template(connection, &tenant, template)?;
            let assets = [
                insert_asset(connection, &tenant, chosen, "small")?,
                insert_asset(connection, &tenant, other, "amber")?,
            ];
            Ok((template, [tube, design], [chosen, other], assets))
        })
        .expect("template with a constraint");
    let mut complete = |held: (Uuid, Uuid)| {
        replica.write(|connection| {
            let run = insert_run(connection, &tenant, template, None)?;
            hold_asset(connection, &tenant, run, tube, held)?;
            let reading = Reading { model: Some(chosen), ..Reading::default() };
            let new = new_value(connection, &tenant, template, design, reading)?;
            record_value(connection, &tenant, run, design, 1, &new)?;
            complete_run(connection, &tenant, run)
        })
    };
    complete((chosen, assets[0])).expect("run over a tube of the chosen design");
    assert_message(
        complete((other, assets[1])).expect_err("run over a tube of another design"),
        "Constraint descends_from of procedure template keep to the design does not hold",
    );
}

/// A device completes a transfer that fits the destination, and refuses one
/// above its capacity. Without the property on the device it judges nothing.
///
/// Row T471.
#[test]
fn a_transfer_fits_the_capacity_of_its_destination() {
    let (mut replica, tenant, model) = lookup_replica();
    let (template, [destination, volume], [sized, unsized_model], [small, unknown]) = replica
        .deliver(|connection| {
            let sized = insert_model(connection, &tenant, "sized tube", Some(model))?;
            let unsized_model = insert_model(connection, &tenant, "unsized tube", Some(model))?;
            insert_ancestor(connection, &tenant, model, model, None)?;
            for descendant in [sized, unsized_model] {
                insert_ancestor(connection, &tenant, descendant, descendant, None)?;
                insert_ancestor(connection, &tenant, descendant, model, Some(model))?;
            }
            let capacity =
                insert_property(connection, &tenant, sized, "number", ValueStorage::Float)?;
            let namespace = tenant.namespace();
            update(
                model_property_declarations::table.find((namespace, sized, namespace, capacity)),
            )
            .set(model_property_declarations::name.eq("volume"))
            .execute(connection)?;
            let declared = (namespace, sized, namespace, capacity);
            let table = TableKind::ModelPropertyValues;
            let value = insert_owned_number(connection, &tenant, sized, table, declared, 50.0)?;
            insert_into(model_property_values::table)
                .values((
                    model_property_values::namespace_id.eq(namespace),
                    model_property_values::id.eq(value),
                    model_property_values::organization_namespace_id
                        .eq(tenant.organization().namespace_id),
                    model_property_values::organization_id.eq(tenant.organization().id),
                    model_property_values::asset_model_namespace_id.eq(namespace),
                    model_property_values::asset_model_id.eq(sized),
                    model_property_values::declaration_namespace_id.eq(namespace),
                    model_property_values::declaration_id.eq(capacity),
                    model_property_values::declaration_model_namespace_id.eq(namespace),
                    model_property_values::declaration_model_id.eq(sized),
                ))
                .execute(connection)?;
            let template = insert_template(connection, &tenant, "transfer")?;
            let destination =
                insert_asset_variable(connection, &tenant, template, model, "destination", false)?;
            let volume = insert_number_variable(
                connection,
                &tenant,
                template,
                "volume",
                "input",
                ("volume", "L", "mL"),
            )?;
            insert_constraint(
                connection,
                &tenant,
                template,
                "within_capacity",
                &[volume, destination],
            )?;
            publish_template(connection, &tenant, template)?;
            let assets = [
                insert_asset(connection, &tenant, sized, "small")?,
                insert_asset(connection, &tenant, unsized_model, "unknown")?,
            ];
            Ok((template, [destination, volume], [sized, unsized_model], assets))
        })
        .expect("template with a capacity check");
    let mut transfer = |held: (Uuid, Uuid), reading: f64| {
        replica.write(|connection| {
            let run = insert_run(connection, &tenant, template, None)?;
            hold_asset(connection, &tenant, run, destination, held)?;
            record_number(connection, &tenant, run, volume, 1, reading)?;
            complete_run(connection, &tenant, run)
        })
    };
    transfer((sized, small), 40.0).expect("transfer below the capacity");
    assert_message(
        transfer((sized, small), 60.0).expect_err("transfer above the capacity"),
        "Constraint within_capacity of procedure template transfer does not hold",
    );
    transfer((unsized_model, unknown), 60.0).expect("transfer without a known capacity");
}

/// Row T499.
#[test]
fn a_study_that_unblinds_itself_is_published() {
    let (mut replica, tenant, model) = lookup_replica();
    let study = replica
        .deliver(|connection| {
            let allocate = insert_template(connection, &tenant, "allocate to group")?;
            let allocated =
                insert_asset_variable(connection, &tenant, allocate, model, "animal", false)?;
            let group = insert_required_number(connection, &tenant, allocate, "group", "output")?;
            let measure = insert_template(connection, &tenant, "measure infarct size")?;
            let measured =
                insert_asset_variable(connection, &tenant, measure, model, "animal", false)?;
            let requirement = Requirement {
                template: measure,
                input: (measured, "asset"),
                owner: &tenant,
                required: (allocate, allocated),
                presence: "hidden",
                through_sources: false,
                maximum_age: None,
                hidden: Some(group),
            };
            insert_requirement(connection, &tenant, requirement)?;
            let study = insert_template(connection, &tenant, "study")?;
            let animal = insert_asset_variable(connection, &tenant, study, model, "animal", false)?;
            let mut steps = Vec::new();
            for (position, (called, held)) in
                (0..).zip([(allocate, allocated), (measure, measured)])
            {
                publish_template(connection, &tenant, called)?;
                let bindings = [(held, animal)];
                steps.push(insert_call(
                    connection, &tenant, study, called, position, None, &bindings,
                )?);
            }
            insert_edge(connection, &tenant, study, (steps[0], 0), (steps[1], 1))?;
            insert_failure_default(connection, &tenant, study)?;
            Ok(study)
        })
        .expect("a study of one animal");
    replica.write(|connection| publish_template(connection, &tenant, study)).expect("publication");
    assert_eq!(
        procedure_templates::table
            .filter(procedure_templates::id.eq(study))
            .select(procedure_templates::state_id)
            .first::<String>(replica.connection())
            .expect("state"),
        "published"
    );
}

/// Row T379.
#[test]
fn a_model_holds_a_property_its_ancestor_declares() {
    let (mut replica, tenant, model) = lookup_replica();
    let (coated, material) = replica
        .deliver(|connection| {
            let coated = insert_model(connection, &tenant, "coated tube", Some(model))?;
            insert_ancestor(connection, &tenant, model, model, None)?;
            insert_ancestor(connection, &tenant, coated, coated, None)?;
            insert_ancestor(connection, &tenant, coated, model, Some(model))?;
            let material = insert_property(connection, &tenant, model, "text", ValueStorage::Text)?;
            Ok((coated, material))
        })
        .expect("a model below the one with the property");
    let value = replica
        .write(|connection| {
            let glass = Payload::Text("glass");
            store_property_of(connection, &tenant, coated, (model, material), glass)
        })
        .expect("material of the coated tube");
    assert_eq!(
        model_property_values::table
            .filter(model_property_values::id.eq(value))
            .select((
                model_property_values::asset_model_id,
                model_property_values::declaration_model_id,
            ))
            .first::<(Uuid, Uuid)>(replica.connection())
            .expect("property"),
        (coated, model)
    );
}

/// Rows T94, T124, T125, T126 and T376.
#[test]
fn a_chosen_model_types_what_its_run_produces() {
    let (mut replica, tenant, model) = lookup_replica();
    let (run, [design, aliquot], [chosen, below], tube) = replica
        .deliver(|connection| {
            let chosen = insert_model(connection, &tenant, "cryotube", Some(model))?;
            let below = insert_model(connection, &tenant, "coded cryotube", Some(chosen))?;
            for descendant in [model, chosen, below] {
                insert_ancestor(connection, &tenant, descendant, descendant, None)?;
            }
            insert_ancestor(connection, &tenant, chosen, model, Some(model))?;
            insert_ancestor(connection, &tenant, below, chosen, Some(chosen))?;
            insert_ancestor(connection, &tenant, below, model, Some(chosen))?;
            let template = insert_template(connection, &tenant, "take an aliquot")?;
            let design = insert_declaration(
                connection,
                &tenant,
                template,
                TableKind::ProcedureTemplateVariables,
                "asset_model",
                ValueStorage::AssetModel,
                Some((&tenant, model)),
            )?;
            insert_variable_row(connection, &tenant, template, design, "design")?;
            let produced = ("aliquot", "produced", false);
            let aliquot = insert_held_variable(connection, &tenant, template, model, produced)?;
            update(value_declarations::table.filter(value_declarations::id.eq(aliquot)))
                .set((
                    value_declarations::asset_model_namespace_id.eq(None::<Uuid>),
                    value_declarations::asset_model_id.eq(None::<Uuid>),
                    value_declarations::asset_model_organization_namespace_id.eq(None::<Uuid>),
                    value_declarations::asset_model_organization_id.eq(None::<Uuid>),
                    value_declarations::typing_declaration_namespace_id.eq(tenant.namespace()),
                    value_declarations::typing_declaration_id.eq(design),
                ))
                .execute(connection)?;
            publish_template(connection, &tenant, template)?;
            let run = insert_run(connection, &tenant, template, None)?;
            let tube = insert_asset(connection, &tenant, below, "aliquot")?;
            Ok((run, [design, aliquot], [chosen, below], tube))
        })
        .expect("a template whose product takes its model from a choice");
    let (chosen_model, produced) = replica
        .write(|connection| {
            let reading = Reading { model: Some(chosen), ..Reading::default() };
            let new = new_value(connection, &tenant, run.template, design, reading)?;
            let chosen_model = record_value(connection, &tenant, run, design, 1, &new)?;
            let produced = hold_asset(connection, &tenant, run, aliquot, (below, tube))?;
            Ok((chosen_model, produced))
        })
        .expect("an aliquot below the chosen model");
    assert_eq!(read_value(&mut replica, &tenant, run, chosen_model).model, Some(chosen));
    assert_eq!(read_value(&mut replica, &tenant, run, produced).model, Some(below));
}

/// Row T128.
#[test]
fn an_instrument_known_by_its_model_completes_its_run() {
    let (mut replica, tenant, model) = lookup_replica();
    let (run, balance) = replica
        .deliver(|connection| {
            let template = insert_template(connection, &tenant, "weigh")?;
            let held = ("balance", "instrument", false);
            let balance = insert_held_variable(connection, &tenant, template, model, held)?;
            publish_template(connection, &tenant, template)?;
            Ok((insert_run(connection, &tenant, template, None)?, balance))
        })
        .expect("a run with a balance");
    let value = replica
        .write(|connection| {
            let reading = Reading { model: Some(model), ..Reading::default() };
            let new = new_value(connection, &tenant, run.template, balance, reading)?;
            let value = record_value(connection, &tenant, run, balance, 1, &new)?;
            complete_run(connection, &tenant, run)?;
            Ok(value)
        })
        .expect("completed weighing");
    assert_eq!(
        values::table
            .filter(values::id.eq(value))
            .select((values::role_id, values::bound_asset_model_id, values::bound_asset_id))
            .first::<(Option<String>, Option<Uuid>, Option<Uuid>)>(replica.connection())
            .expect("balance"),
        (Some("instrument".to_owned()), Some(model), None)
    );
}

/// Rows T131, T132, T133, T134, T136 and T437.
#[test]
fn an_inherited_value_repeats_the_one_of_its_caller() {
    let (mut replica, tenant, model) = lookup_replica();
    let (weigh, tube, parent, step, asset) = replica
        .deliver(|connection| {
            let weigh = insert_weighing(connection, &tenant, model, "weigh", true)?;
            let caller = insert_template(connection, &tenant, "grind")?;
            let held = ("tube", "consumed", false);
            let tube = insert_held_variable(connection, &tenant, caller, model, held)?;
            let bindings = [(weigh.tube, tube)];
            let step =
                insert_call(connection, &tenant, caller, weigh.template, 0, None, &bindings)?;
            insert_failure_default(connection, &tenant, caller)?;
            publish_template(connection, &tenant, caller)?;
            let parent = insert_run(connection, &tenant, caller, None)?;
            let asset = insert_asset(connection, &tenant, model, "tube")?;
            Ok((weigh, tube, parent, step, asset))
        })
        .expect("a grinding that weighs its tube");
    let (held, inherited) = replica
        .write(|connection| {
            let known = (model, asset);
            let inherited = hold_asset(connection, &tenant, parent, tube, known)?;
            let child = insert_run(connection, &tenant, weigh.template, Some((parent, step)))?;
            let held = hold_asset(connection, &tenant, child, weigh.tube, known)?;
            let minted = tenant.namespace();
            insert_inheritance(connection, &tenant, minted, (child, held), (parent, inherited))?;
            Ok((held, inherited))
        })
        .expect("a weighing of the tube of its caller");
    assert_eq!(
        aps::asset_value_inheritances::table
            .select((
                aps::asset_value_inheritances::value_id,
                aps::asset_value_inheritances::parent_value_id,
            ))
            .load::<(Uuid, Uuid)>(replica.connection())
            .expect("inheritances"),
        [(held, inherited)]
    );
    let mut read = |value: Uuid| {
        values::table
            .filter(values::id.eq(value))
            .select((
                values::storage_id,
                values::role_id.assume_not_null(),
                values::bound_asset_model_id,
                values::bound_asset_id,
            ))
            .first::<(ValueStorage, String, Option<Uuid>, Option<Uuid>)>(replica.connection())
            .expect("held tube")
    };
    for (value, role) in [(inherited, "consumed"), (held, "input")] {
        let expected = (ValueStorage::Asset, role.to_owned(), Some(model), Some(asset));
        assert_eq!(read(value), expected);
    }
}

/// Rows T143 and T144.
#[test]
fn a_late_tube_enters_a_waiting_batch_at_its_first_step() {
    let mut batch = BatchRun::new(3);
    let (dry, read) = (batch.dry, batch.read);
    batch.weigh(0..3);
    let (load, _) = batch.load(dry, "in_progress", &[(0, 1), (1, 1), (2, 1)], &[]).expect("load");
    batch.complete(load).expect("dried load");
    for tube in 0..3 {
        batch.decide(dry, tube, 1, Some("done"));
    }
    batch.assert_states(read, "S1.1 S1.1 S1.1");
    let BatchRun { replica, tenant, run, tubes, .. } = &mut batch;
    let model = assets::table
        .filter(assets::id.eq(tubes[0]))
        .select(assets::model_id)
        .first::<Uuid>(replica.connection())
        .expect("model of a tube");
    let all = procedure_values::table
        .filter(procedure_values::procedure_id.eq(run.id))
        .select(procedure_values::variable_id)
        .first::<Uuid>(replica.connection())
        .expect("variable of the batch");
    let late = replica
        .deliver(|connection| insert_asset(connection, tenant, model, "late tube"))
        .expect("late tube");
    tubes.push(late);
    batch.batch = replica
        .write(|connection| {
            let new = new_value(connection, tenant, run.template, all, Reading::default())?;
            let grown = record_value(connection, tenant, *run, all, 2, &new)?;
            for (tube, position) in tubes.iter().zip(1..) {
                insert_element(connection, tenant, (*run, grown), Some(*tube), position)?;
            }
            insert_correction(connection, tenant, *run, all, 2, false)?;
            Ok(grown)
        })
        .expect("a larger batch");
    batch.assert_states(read, "S1.1 S1.1 S1.1 S0.1");
    batch.weigh([3]);
    batch.assert_states(dry, "S5.1 S5.1 S5.1 S1.1");
    let blanks = [batch.blanks[0], batch.blanks[1]];
    let (load, _) = batch.load(dry, "in_progress", &[(3, 1)], &blanks).expect("late load");
    batch.complete(load).expect("dried late tube");
    batch.decide(dry, 3, 1, Some("done"));
    batch.assert_states(read, "S1.1 S1.1 S1.1 S1.1");
}

/// Row T146.
#[test]
fn a_run_splits_its_sample_and_iterates_the_replicates() {
    let (mut replica, tenant, model) = lookup_replica();
    let (weigh, split, [sample, replicates], step, [tube, first, second, third, fourth, fifth]) =
        replica
            .deliver(|connection| {
                let weigh = insert_weighing(connection, &tenant, model, "weigh", true)?;
                let split = insert_template(connection, &tenant, "split")?;
                let sample =
                    insert_asset_variable(connection, &tenant, split, model, "sample", false)?;
                let held = ("replicates", "produced", true);
                let replicates = insert_held_variable(connection, &tenant, split, model, held)?;
                update(value_declarations::table.filter(value_declarations::id.eq(replicates)))
                    .set(value_declarations::minimum_count.eq(3))
                    .execute(connection)?;
                let step = insert_call(
                    connection,
                    &tenant,
                    split,
                    weigh.template,
                    0,
                    Some(replicates),
                    &[(weigh.tube, replicates)],
                )?;
                insert_failure_default(connection, &tenant, split)?;
                publish_template(connection, &tenant, split)?;
                let mut assets = [split; 6];
                for (asset, name) in assets.iter_mut().zip(["tube", "1", "2", "3", "4", "5"]) {
                    *asset = insert_asset(connection, &tenant, model, name)?;
                }
                Ok((weigh, split, [sample, replicates], step, assets))
            })
            .expect("a template that splits a tube");
    let divide = |replica: &mut Replica, parts: &[Uuid]| {
        replica
            .write(|connection| {
                let run = insert_run(connection, &tenant, split, None)?;
                hold_asset(connection, &tenant, run, sample, (model, tube))?;
                let new = new_value(connection, &tenant, split, replicates, Reading::default())?;
                let held = record_value(connection, &tenant, run, replicates, 1, &new)?;
                for (part, position) in parts.iter().zip(1..) {
                    insert_element(connection, &tenant, (run, held), Some(*part), position)?;
                }
                Ok((run, held))
            })
            .expect("split tube")
    };
    let parts = [first, second, third];
    let (run, held) = divide(&mut replica, &parts);
    assert_eq!(situations(replica.connection(), (run, step), &parts), "S1.1 S1.1 S1.1");
    replica
        .write(|connection| {
            for part in parts {
                let weighing = insert_run_over(
                    connection,
                    &tenant,
                    weigh.template,
                    Some((run, step)),
                    Some((held, part)),
                    1,
                    "in_progress",
                )?;
                complete_run(connection, &tenant, weighing)?;
            }
            complete_run(connection, &tenant, run)
        })
        .expect("weighed replicates");
    assert_eq!(situations(replica.connection(), (run, step), &parts), "S5.1 S5.1 S5.1");

    let (short, held) = divide(&mut replica, &[fourth, fifth]);
    replica
        .write(|connection| {
            for part in [fourth, fifth] {
                let sample = (held, part);
                let weighing = insert_run_over(
                    connection,
                    &tenant,
                    weigh.template,
                    Some((short, step)),
                    Some(sample),
                    1,
                    "in_progress",
                )?;
                complete_run(connection, &tenant, weighing)?;
            }
            insert_deviation(connection, &tenant, short, held)?;
            complete_run(connection, &tenant, short)
        })
        .expect("two replicates with a deviation");
    let sources = asset_sources::table
        .select((asset_sources::asset_id, asset_sources::source_asset_id))
        .load::<(Uuid, Uuid)>(replica.connection())
        .expect("sources")
        .into_iter()
        .collect::<HashSet<_>>();
    let expected = [first, second, third, fourth, fifth].map(|part| (part, tube));
    assert_eq!(sources, HashSet::from(expected));
}

/// Row T446.
#[test]
fn a_tube_is_produced_again_after_a_correction_or_an_abort() {
    let (mut replica, tenant, model) = lookup_replica();
    let (template, lot, [tube_a, tube_b, tube_c]) = replica
        .deliver(|connection| {
            let template = insert_template(connection, &tenant, "pool")?;
            let held = ("lot", "produced", false);
            let lot = insert_held_variable(connection, &tenant, template, model, held)?;
            publish_template(connection, &tenant, template)?;
            let mut tubes = [template; 3];
            for (tube, name) in tubes.iter_mut().zip(["A", "B", "C"]) {
                *tube = insert_asset(connection, &tenant, model, name)?;
            }
            Ok((template, lot, tubes))
        })
        .expect("a template that produces a lot");
    let start = |replica: &mut Replica| {
        replica.write(|connection| insert_run(connection, &tenant, template, None)).expect("run")
    };
    let produce = |replica: &mut Replica, run: Run, version: i32, tube: Uuid| {
        replica
            .write(|connection| {
                let reading = Reading { model: Some(model), ..Reading::default() };
                let mut new = new_value(connection, &tenant, template, lot, reading)?;
                new.asset = Some(tube);
                record_value(connection, &tenant, run, lot, version, &new)?;
                if version > 1 {
                    insert_correction(connection, &tenant, run, lot, version, false)?;
                }
                Ok(())
            })
            .expect("produced lot");
    };
    let corrected = start(&mut replica);
    for (version, tube) in (1..).zip([tube_a, tube_b, tube_a]) {
        produce(&mut replica, corrected, version, tube);
    }
    for status in ["aborted", "failed"] {
        let given_up = start(&mut replica);
        produce(&mut replica, given_up, 1, tube_c);
        replica
            .write(|connection| {
                update(aps::procedures::table.find((tenant.namespace(), given_up.id)))
                    .set((
                        aps::procedures::status_id.eq(status),
                        aps::procedures::ended_at.eq(TimestampUTC::now()),
                        aps::procedures::note.eq("The lot was spilled."),
                    ))
                    .execute(connection)
            })
            .expect("run that ends early");
    }
    let attempt = start(&mut replica);
    produce(&mut replica, attempt, 1, tube_c);
    let produced = |replica: &mut Replica, run: Run| {
        procedure_values::table
            .inner_join(
                values::table.on(values::id
                    .eq(procedure_values::id)
                    .and(values::resource_id.eq(procedure_values::procedure_id))),
            )
            .filter(procedure_values::procedure_id.eq(run.id))
            .order(procedure_values::version)
            .select(values::bound_asset_id.assume_not_null())
            .load::<Uuid>(replica.connection())
            .expect("versions")
    };
    assert_eq!(produced(&mut replica, corrected), [tube_a, tube_b, tube_a]);
    assert_eq!(produced(&mut replica, attempt), [tube_c]);
}

/// Rows T164, T165 and T647.
#[test]
fn a_short_load_completes_with_a_deviation_and_a_short_plate_fails() {
    let mut batch = BatchRun::new(5);
    let (dry, read) = (batch.dry, batch.read);
    batch.weigh(0..5);
    let (full, _) = batch.load(dry, "in_progress", &[(0, 1), (1, 1), (2, 1)], &[]).expect("load");
    batch.complete(full).expect("dried load");
    let (short, held) = batch.load(dry, "in_progress", &[(3, 1), (4, 1)], &[]).expect("short load");
    let BatchRun { replica, tenant, .. } = &mut batch;
    replica
        .write(|connection| {
            insert_deviation(connection, tenant, short, held)?;
            complete_run(connection, tenant, short)
        })
        .expect("short load with its deviation");
    batch.assert_states(dry, "S3.1 S3.1 S3.1 S3.1 S3.1");
    for tube in 0..5 {
        batch.decide(dry, tube, 1, Some("done"));
    }
    let (plate, _) =
        batch.load(read, "in_progress", &[(0, 1), (1, 1), (2, 1)], &[]).expect("plate");
    batch.decide(read, 0, 1, None);
    batch.close(plate, "failed", "Two wells are too few.").expect("failed plate");
    batch.assert_states(read, "S8.1 S6.1 S6.1 S1.1 S1.1");
}

/// Row T646.
#[test]
fn a_strict_load_completes_beside_the_tubes_that_failed() {
    let mut batch = BatchRun::new(4);
    let dry = batch.dry;
    batch
        .replica
        .deliver(|connection| {
            update(value_declarations::table.filter(value_declarations::id.eq(dry.variable)))
                .set(value_declarations::shortfall_fails.eq(true))
                .execute(connection)
        })
        .expect("a strict minimum of three");
    batch.weigh(0..4);
    let samples = [(0, 1), (1, 1), (2, 1), (3, 1)];
    let (load, _) = batch.load(dry, "in_progress", &samples, &[]).expect("load");
    let BatchRun { replica, tenant, run, batch: all, tubes, .. } = &mut batch;
    replica
        .write(|connection| {
            let failed = Outcome::Failure(true, None, Some("The tube broke."));
            let sample = (tubes[0], 1, 1);
            insert_decision(connection, tenant, (*run, dry.step), *all, sample, failed, None)?;
            complete_run(connection, tenant, load)
        })
        .expect("three tubes of four");
    batch.assert_states(dry, "S8.1 S3.1 S3.1 S3.1");
    batch.decide(dry, 1, 1, None);
    batch.assert_states(dry, "S8.1 S8.1 S3.1 S3.1");
    assert_eq!(
        aps::procedures::table
            .filter(aps::procedures::id.eq(load.id))
            .select(aps::procedures::status_id)
            .first::<String>(batch.replica.connection())
            .expect("status"),
        "completed"
    );
}

/// Rows T144, T242, T243, T274, T278, T279, T281, T293, T294, T584 and T586.
#[test]
fn a_tube_moves_only_by_an_event_of_its_situation() {
    let mut day = EndedRun::new();
    for tube in 0..8 {
        let weighing = day.handle(WEIGH, tube, "in_progress").expect("weighing");
        day.close(weighing, "completed", None).expect("weighed tube");
    }
    let dried = (1..8)
        .map(|tube| day.handle(DRY, tube, "in_progress").expect("drying"))
        .collect::<Vec<_>>();
    let open = dried[2];
    for tube in [1, 5, 6, 7] {
        day.close(dried[tube - 1], "completed", None).expect("dried tube");
    }
    for tube in [2, 4] {
        day.close(dried[tube - 1], "aborted", Some("The oven lost power.")).expect("aborted");
    }
    let [again, done] = ["again", "done"].map(|outcome| Outcome::Loop(outcome, None, None));
    day.decide(DRY, 1, again).expect("another pass");
    for tube in 5..8 {
        day.decide(DRY, tube, done).expect("dry tube");
    }
    day.assert_states(DRY, "S1.1 S4.1 S6.1 S2.1 S6.1 S5.1 S5.1 S5.1 S0.1");

    for tube in [1, 5] {
        let error = day.decide(DRY, tube, done).expect_err("second decision on one pass");
        assert!(
            matches!(error, Error::DatabaseError(DatabaseErrorKind::UniqueViolation, _)),
            "{error}"
        );
    }
    let burst = Outcome::Failure(true, None, Some("The tube burst."));
    day.decide(DRY, 4, burst).expect("aborted tube that failed");
    day.assert_states(DRY, "S1.1 S4.1 S6.1 S2.1 S8.1 S5.1 S5.1 S5.1 S0.1");

    day.decide(STORE, 6, Outcome::Skip(None)).expect("storage left out");
    day.decide(STORE, 7, burst).expect("tube that failed before its storage");
    day.assert_states(STORE, "S0.1 S0.1 S0.1 S0.1 S0.1 S1.1 S7.1 S8.1 S0.1");
    let stop = day.end(day.steps[STORE], "The freezer broke.").expect("end of the storage");
    day.end_tube(stop, 5, 1).expect("ended tube");
    day.assert_states(STORE, "S0.1 S0.1 S0.1 S0.1 S0.1 S8.1 S7.1 S8.1 S0.1");

    let batch = procedure_values::table
        .filter(procedure_values::id.eq(day.batch))
        .select(procedure_values::variable_id)
        .first::<Uuid>(day.replica.connection())
        .expect("variable of the batch");
    let EndedRun { replica, tenant, tubes, .. } = &mut day;
    let model = assets::table
        .filter(assets::id.eq(tubes[0]))
        .select(assets::model_id)
        .first::<Uuid>(replica.connection())
        .expect("model of a tube");
    let late = replica
        .deliver(|connection| insert_asset(connection, tenant, model, "late tube"))
        .expect("late tube");
    tubes.push(late);
    day.regroup(batch, 2, &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9]);
    day.assert_states(DRY, "S1.1 S4.1 S6.1 S2.1 S8.1 S5.1 S5.1 S5.1 S0.1 S0.1");
    day.assert_states(STORE, "S0.1 S0.1 S0.1 S0.1 S0.1 S8.1 S7.1 S8.1 S0.1 S0.1");

    day.close(day.run, "aborted", Some("The day is over.")).expect("aborted day");
    day.assert_states(DRY, "S1.1 S4.1 S6.1 S2.1 S8.1 S5.1 S5.1 S5.1 S0.1 S0.1");
    let EndedRun { replica, tenant, .. } = &mut day;
    replica
        .deliver(|connection| {
            update(aps::procedures::table.find((tenant.namespace(), open.id)))
                .set((
                    aps::procedures::status_id.eq("aborted"),
                    aps::procedures::ended_at.eq(TimestampUTC::now()),
                ))
                .execute(connection)
        })
        .expect("the server aborts the drying under way");
    day.assert_states(DRY, "S1.1 S4.1 S6.1 S6.1 S8.1 S5.1 S5.1 S5.1 S0.1 S0.1");
}

/// Rows T251, T253, T254, T257 and T307.
#[test]
fn a_correction_leaves_each_tube_where_it_stands() {
    let mut run = DecisionRun::new();
    let weigh = (run.weigh.template, run.weigh.mass);
    let hand = (run.hand.template, run.hand.mass);
    let dry = (run.dry.template, run.dry.mass);
    let (tubes, drying) = (run.tubes, (run.run, run.steps[2]));
    let mut weighed = Vec::new();
    for (tube, asset) in tubes.iter().enumerate() {
        weighed.push(run.perform(0, weigh, (tube, 1), Some(20.0)).expect("weighing").0);
        if tube > 0 {
            let choice = Outcome::Branch(hand.0, Some(hand.0));
            run.settle(1, (*asset, 1, 1), choice, None).expect("choice");
            run.perform(1, hand, (tube, 1), None).expect("grinding");
        }
    }
    run.perform(2, dry, (2, 1), Some(12.0)).expect("drying");
    let DecisionRun { replica, tenant, batch, .. } = &mut run;
    replica
        .write(|connection| {
            for (tube, aborted) in [(1, false), (3, true)] {
                let sample = Some((*batch, tubes[tube]));
                let caller = Some(drying);
                let started = "in_progress";
                let opened =
                    insert_run_over(connection, tenant, dry.0, caller, sample, 1, started)?;
                if aborted {
                    update(aps::procedures::table.find((tenant.namespace(), opened.id)))
                        .set((
                            aps::procedures::status_id.eq("aborted"),
                            aps::procedures::ended_at.eq(TimestampUTC::now()),
                            aps::procedures::note.eq("The oven lost power."),
                        ))
                        .execute(connection)?;
                }
            }
            Ok(())
        })
        .expect("a drying under way and an aborted one");
    assert_eq!(situations(replica.connection(), drying, &tubes), "S0.1 S2.1 S3.1 S6.1");
    replica
        .write(|connection| {
            weighed.iter().try_for_each(|weighing| {
                correct_number(connection, tenant, *weighing, weigh.1, 2, 21.0, false).map(drop)
            })
        })
        .expect("corrected masses");
    assert_eq!(situations(replica.connection(), drying, &tubes), "S0.1 S2.1 S3.1 S6.1");

    for (attempt, failed, reason, expected) in [
        (1, false, Some("It was kept cold."), "S0.1 S2.1 S3.1 S6.1"),
        (2, true, None, "S0.1 S2.1 S3.1 S8.1"),
    ] {
        let proposed = Outcome::Failure(failed, Some(true), None);
        let decision =
            run.settle(2, (tubes[3], 1, attempt), proposed, reason).expect("proposed failure");
        run.read(decision, "now", &[Form::Now]).expect("what the rule read");
        assert_eq!(situations(run.replica.connection(), drying, &tubes), expected);
    }
}

/// The server delivers the run with its animal, so the recorder writes nothing
/// until the run completes.
///
/// Row T503.
#[test]
fn a_value_no_person_records_asks_for_no_blinding() {
    let (mut replica, tenant, model) = lookup_replica();
    let (run, held, size) = replica
        .deliver(|connection| {
            insert_walk_functions(connection)?;
            let allocate = insert_template(connection, &tenant, "allocate to group")?;
            let allocated =
                insert_asset_variable(connection, &tenant, allocate, model, "animal", false)?;
            let group = insert_required_number(connection, &tenant, allocate, "group", "output")?;
            let measure = insert_template(connection, &tenant, "measure infarct size")?;
            let held = insert_asset_variable(connection, &tenant, measure, model, "animal", false)?;
            let dose = insert_required_number(connection, &tenant, measure, "dose", "input")?;
            let total = insert_required_number(connection, &tenant, measure, "total", "local")?;
            insert_derivation(connection, &tenant, measure, total, "walk_sum", &[dose, dose])?;
            let size = insert_required_number(connection, &tenant, measure, "size", "output")?;
            set_optional_value(connection, &tenant, measure, size, true, None)?;
            let requirement = Requirement {
                template: measure,
                input: (held, "asset"),
                owner: &tenant,
                required: (allocate, allocated),
                presence: "hidden",
                through_sources: false,
                maximum_age: None,
                hidden: Some(group),
            };
            insert_requirement(connection, &tenant, requirement)?;
            for template in [allocate, measure] {
                publish_template(connection, &tenant, template)?;
            }
            let study = insert_template(connection, &tenant, "study")?;
            let animal = insert_asset_variable(connection, &tenant, study, model, "animal", false)?;
            let bindings = [(held, animal)];
            let step = insert_call(connection, &tenant, study, measure, 0, None, &bindings)?;
            insert_fixed_argument(connection, &tenant, (study, step), (measure, dose), 20.0)?;
            insert_failure_default(connection, &tenant, study)?;
            publish_template(connection, &tenant, study)?;
            let mouse = (model, insert_asset(connection, &tenant, model, "mouse")?);
            allocate_group(connection, &tenant, (allocate, allocated, group), mouse)?;
            let parent = insert_run(connection, &tenant, study, None)?;
            hold_asset(connection, &tenant, parent, animal, mouse)?;
            let run = insert_run(connection, &tenant, measure, Some((parent, step)))?;
            hold_asset(connection, &tenant, run, held, mouse)?;
            Ok((run, held, size))
        })
        .expect("a measurement of an allocated mouse");
    assert_message(
        replica
            .write(|connection| record_number(connection, &tenant, run, size, 1, 12.0))
            .expect_err("a size its recorder reads the group of"),
        UNBLINDED,
    );
    replica
        .write(|connection| complete_run(connection, &tenant, run))
        .expect("a run whose recorder wrote no value");
    assert_eq!(
        procedure_values::table
            .filter(procedure_values::procedure_id.eq(run.id))
            .select(procedure_values::variable_id)
            .load::<Uuid>(replica.connection())
            .expect("values of the run"),
        [held]
    );
}

diesel::table! {
    /// What each variable of a run holds, as the view `procedure_readings`
    /// tells.
    procedure_readings (procedure_id, variable_id) {
        procedure_id -> rosetta_uuid::diesel_impls::Uuid,
        variable_id -> rosetta_uuid::diesel_impls::Uuid,
        float_value -> Nullable<Double>,
    }
}

const UNFOLLOWED: &str = "Derived value differs from its current inputs";

/// A run that rinses three tubes and weighs each in passes, with the mean of
/// their masses, which instructs how much to pour.
struct MeanRun {
    replica: Replica,
    tenant: Tenant,
    run: Run,
    /// The variable of the tubes.
    all: Uuid,
    batch: Uuid,
    tubes: Vec<Uuid>,
    rinse: Weighing,
    weigh: Weighing,
    /// Rinsing and weighing.
    steps: [Uuid; 2],
    mean: Uuid,
    poured: Uuid,
}

impl MeanRun {
    fn new() -> Self {
        let (mut replica, tenant, model) = lookup_replica();
        let (template, all, rinse, weigh, steps, [mean, poured], tubes) = replica
            .deliver(|connection| {
                let rinse = insert_weighing(connection, &tenant, model, "rinse", true)?;
                let weigh = insert_weighing(connection, &tenant, model, "weigh", false)?;
                let parent = insert_template(connection, &tenant, "weigh the tubes")?;
                let all = insert_asset_variable(connection, &tenant, parent, model, "tubes", true)?;
                let (quantity, code, _) = MILLIGRAMS;
                let [mass, mean, poured] =
                    [("mass", "local", "mg"), ("mean", "local", "g"), ("poured", "input", "mg")]
                        .map(|(name, direction, unit)| {
                            let unit = (quantity, code, unit);
                            insert_number_variable(
                                connection, &tenant, parent, name, direction, unit,
                            )
                        });
                let [mass, mean, poured] = [mass?, mean?, poured?];
                set_optional_value(connection, &tenant, parent, poured, true, Some(7.0))?;
                insert_derivation(connection, &tenant, parent, mean, "mean_of", &[mass])?;
                update(
                    procedure_template_derived_variables::table
                        .filter(procedure_template_derived_variables::variable_id.eq(mean)),
                )
                .set((
                    procedure_template_derived_variables::instructs_variable_namespace_id
                        .eq(tenant.namespace()),
                    procedure_template_derived_variables::instructs_variable_id.eq(poured),
                ))
                .execute(connection)?;
                let mut call = |child: &Weighing, position, bindings: &[(Uuid, Uuid)]| {
                    let child = child.template;
                    insert_call(connection, &tenant, parent, child, position, Some(all), bindings)
                };
                let steps = [
                    call(&rinse, 0, &[(rinse.tube, all)])?,
                    call(&weigh, 1, &[(weigh.tube, all), (weigh.mass, mass)])?,
                ];
                insert_edge(connection, &tenant, parent, (steps[0], 0), (steps[1], 1))?;
                for (step, repeated) in steps.into_iter().zip([false, true]) {
                    update(
                        procedure_template_steps::table
                            .filter(procedure_template_steps::id.eq(step)),
                    )
                    .set((
                        procedure_template_steps::repeated.eq(repeated),
                        procedure_template_steps::waits_for_batch.eq(false),
                    ))
                    .execute(connection)?;
                }
                insert_failure_default(connection, &tenant, parent)?;
                publish_template(connection, &tenant, parent)?;
                let tubes = (1..=4)
                    .map(|number| {
                        insert_asset(connection, &tenant, model, &format!("tube {number}"))
                    })
                    .collect::<QueryResult<Vec<_>>>()?;
                Ok((parent, all, rinse, weigh, steps, [mean, poured], tubes))
            })
            .expect("protocol with a mean");
        let (run, batch) = start_mean_run(&mut replica, &tenant, template, all, &tubes);
        Self { replica, tenant, run, all, batch, tubes, rinse, weigh, steps, mean, poured }
    }

    /// Starts another run over the first three tubes.
    fn start(&mut self) {
        let Self { replica, tenant, run, all, tubes, .. } = self;
        (self.run, self.batch) = start_mean_run(replica, tenant, run.template, *all, tubes);
    }

    fn rinse_all(&mut self) {
        for tube in 0..3 {
            let rinsing = self.open(0, self.rinse.template, tube, 1);
            self.close(rinsing, "completed", None);
        }
    }

    fn open(&mut self, step: usize, template: Uuid, tube: usize, pass: i64) -> Run {
        let Self { replica, tenant, run, batch, tubes, steps, .. } = self;
        let caller = Some((*run, steps[step]));
        let sample = Some((*batch, tubes[tube]));
        replica
            .write(|connection| {
                insert_run_over(connection, tenant, template, caller, sample, pass, "in_progress")
            })
            .expect("run over a tube")
    }

    fn close(&mut self, run: Run, status: &str, note: Option<&str>) {
        let key = (self.tenant.namespace(), run.id);
        self.replica
            .write(|connection| {
                update(aps::procedures::table.find(key))
                    .set((
                        aps::procedures::status_id.eq(status),
                        aps::procedures::ended_at.eq(TimestampUTC::now()),
                        aps::procedures::note.eq(note),
                    ))
                    .execute(connection)
            })
            .expect("run that ends");
    }

    /// Weighs `tube` at `pass`.
    fn weigh(&mut self, tube: usize, pass: i64, reading: f64) -> Run {
        let weighing = self.open(1, self.weigh.template, tube, pass);
        let Self { replica, tenant, weigh, .. } = self;
        replica
            .write(|connection| record_number(connection, tenant, weighing, weigh.mass, 1, reading))
            .expect("mass");
        self.close(weighing, "completed", None);
        weighing
    }

    /// Decides on `tube` at `pass` of the weighing.
    fn decide(&mut self, tube: usize, pass: i64, outcome: Outcome<'_>) -> Uuid {
        let Self { replica, tenant, run, batch, tubes, steps, .. } = self;
        let sample = (tubes[tube], pass, 1);
        replica
            .write(|connection| {
                insert_decision(connection, tenant, (*run, steps[1]), *batch, sample, outcome, None)
            })
            .expect("decision on a tube")
    }

    /// Stores the mean of `pass`.
    fn store(&mut self, pass: i64, mean: f64) -> Uuid {
        let Self { replica, tenant, run, mean: variable, .. } = self;
        replica
            .write(|connection| record_mean(connection, tenant, *run, *variable, (pass, 1), mean))
            .expect("mean")
    }

    /// Completes the run, with `mean` as the `version` it stores first.
    fn complete(&mut self, mean: Option<(i32, f64)>) -> QueryResult<usize> {
        let Self { replica, tenant, run, mean: variable, .. } = self;
        replica.write(|connection| {
            if let Some((version, mean)) = mean {
                record_mean(connection, tenant, *run, *variable, (1, version), mean)?;
                if version > 1 {
                    insert_correction(connection, tenant, *run, *variable, version, false)?;
                }
            }
            complete_run(connection, tenant, *run)
        })
    }

    /// The mean the run reads.
    fn mean(&mut self) -> Option<f64> {
        procedure_readings::table
            .filter(procedure_readings::procedure_id.eq(self.run.id))
            .filter(procedure_readings::variable_id.eq(self.mean))
            .select(procedure_readings::float_value)
            .load::<Option<f64>>(self.replica.connection())
            .expect("readings")
            .into_iter()
            .flatten()
            .next()
    }
}

/// Starts a run of `template` whose variable `all` holds the first three of
/// `tubes`.
fn start_mean_run(
    replica: &mut Replica,
    tenant: &Tenant,
    template: Uuid,
    all: Uuid,
    tubes: &[Uuid],
) -> (Run, Uuid) {
    replica
        .deliver(|connection| {
            let run = insert_run(connection, tenant, template, None)?;
            let new = new_value(connection, tenant, template, all, Reading::default())?;
            let batch = record_value(connection, tenant, run, all, 1, &new)?;
            for (tube, position) in tubes[..3].iter().zip(1..) {
                insert_element(connection, tenant, (run, batch), Some(*tube), position)?;
            }
            Ok((run, batch))
        })
        .expect("run over three tubes")
}

/// Records `mean` as the `version` of `variable` for `pass` of `run`.
fn record_mean(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    run: Run,
    variable: Uuid,
    (pass, version): (i64, i32),
    mean: f64,
) -> QueryResult<Uuid> {
    let reading = Reading { float: Some(mean), ..Reading::default() };
    let mut new = new_value(connection, tenant, run.template, variable, reading)?;
    new.pass = pass;
    record_value(connection, tenant, run, variable, version, &new)
}

/// The mean is stored ahead of its readings, and the run reads it once every
/// tube has its mass.
///
/// Rows T331, T598, T599, T600, T601, T602, T603 and T604.
#[test]
fn a_mean_waits_for_every_tube() {
    let mut run = MeanRun::new();
    run.store(1, 20.0);
    assert_eq!(run.mean(), None, "no tube is rinsed");
    run.rinse_all();
    assert_eq!(run.mean(), None, "no tube is weighed");
    run.weigh(0, 1, 10.0);
    run.weigh(1, 1, 20.0);
    assert_eq!(run.mean(), None, "the third tube waits");
    let open = run.open(1, run.weigh.template, 2, 1);
    assert_eq!(run.mean(), None, "the third tube is being weighed");
    run.close(open, "aborted", Some("The balance drifted."));
    assert_eq!(run.mean(), None, "the third weighing was aborted");
    run.weigh(2, 1, 30.0);
    assert_eq!(run.mean(), Some(20.0), "every tube is weighed");
    for tube in [1, 2] {
        run.decide(tube, 1, Outcome::Loop("done", None, None));
    }
    assert_eq!(run.mean(), Some(20.0), "two tubes are done");
    run.decide(0, 1, Outcome::Loop("again", None, None));
    assert_eq!(run.mean(), None, "the first tube goes again");
    run.weigh(0, 2, 4.0);
    run.store(2, 18.0);
    assert_eq!(run.mean(), Some(18.0), "the second pass has its mean");
}

/// Rows T469, T605 and T606.
#[test]
fn a_mean_leaves_out_the_tube_without_a_mass() {
    let mut run = MeanRun::new();
    for outcome in [
        Outcome::Skip(Some("The balance broke.")),
        Outcome::Failure(true, None, Some("The tube broke.")),
    ] {
        run.start();
        run.rinse_all();
        run.weigh(0, 1, 10.0);
        run.weigh(1, 1, 20.0);
        run.store(1, 15.0);
        assert_eq!(run.mean(), None);
        run.decide(2, 1, outcome);
        assert_eq!(run.mean(), Some(15.0));
    }
}

/// The masses are declared in milligrams and the mean in grams, all stored in
/// kilograms.
///
/// Rows T176, T332, T333, T467 and T473.
#[test]
fn a_run_completes_with_the_mean_of_its_own_tubes() {
    let mut run = MeanRun::new();
    let weigh_all = |run: &mut MeanRun, readings: [f64; 3]| {
        run.rinse_all();
        let weighed = [0, 1, 2].map(|tube| run.weigh(tube, 1, readings[tube]));
        for tube in 0..3 {
            run.decide(tube, 1, Outcome::Loop("done", None, None));
        }
        weighed
    };
    let weighed = weigh_all(&mut run, [10.0, 20.0, 30.0]);
    for refused in [None, Some((1, 21.0)), Some((1, 20.000_001))] {
        assert_message(
            run.complete(refused).expect_err("a mean its tubes do not give"),
            UNFOLLOWED,
        );
    }
    run.store(1, 20.0);
    let MeanRun { replica, tenant, weigh, .. } = &mut run;
    replica
        .write(|connection| {
            correct_number(connection, tenant, weighed[1], weigh.mass, 2, 26.0, false)
        })
        .expect("corrected mass");
    assert_message(run.complete(None).expect_err("a mean of the old mass"), UNFOLLOWED);
    run.complete(Some((2, 22.000_000_001))).expect("a mean that follows its corrected mass");

    run.start();
    weigh_all(&mut run, [0.0; 3]);
    run.complete(Some((1, 0.0))).expect("the mean of three empty tubes");
}

/// Row T468.
#[test]
fn a_changed_batch_flags_the_decision_that_read_its_mean() {
    let mut run = MeanRun::new();
    run.rinse_all();
    for (tube, reading) in [10.0, 20.0, 30.0].into_iter().enumerate() {
        run.weigh(tube, 1, reading);
    }
    let mean = run.store(1, 20.0);
    let decision = run.decide(0, 1, Outcome::Loop("done", None, None));
    let flags = |run: &mut MeanRun| {
        procedure_decision_flags::table
            .select((procedure_decision_flags::decision_id, procedure_decision_flags::value_id))
            .load::<(Uuid, Uuid)>(run.replica.connection())
            .expect("flags")
    };
    let MeanRun { replica, tenant, run: deciding, .. } = &mut run;
    let read = [Form::Stored(*deciding, mean)];
    replica
        .write(|connection| {
            insert_decision_input(connection, tenant, *deciding, decision, "mean", &read)
        })
        .expect("read mean");
    assert_eq!(flags(&mut run), []);
    let MeanRun { replica, tenant, run: grown, all, tubes, .. } = &mut run;
    replica
        .write(|connection| {
            let new = new_value(connection, tenant, grown.template, *all, Reading::default())?;
            let batch = record_value(connection, tenant, *grown, *all, 2, &new)?;
            for (tube, position) in tubes.iter().zip(1..) {
                insert_element(connection, tenant, (*grown, batch), Some(*tube), position)?;
            }
            insert_correction(connection, tenant, *grown, *all, 2, false)
        })
        .expect("a fourth tube");
    assert_eq!(run.mean(), None);
    assert_eq!(flags(&mut run), [(decision, mean)]);
}

/// Row T625.
#[test]
fn a_mean_instructs_an_input_before_its_default() {
    let mut run = MeanRun::new();
    let MeanRun { replica, tenant, run: pouring, poured, .. } = &mut run;
    let value = replica
        .write(|connection| record_number(connection, tenant, *pouring, *poured, 1, 20.0))
        .expect("poured mass");
    let told = |run: &mut MeanRun| {
        instructed_values::table
            .filter(instructed_values::value_id.eq(value))
            .select((instructed_values::instructed_float, instructed_values::deviates))
            .first::<(Option<f64>, bool)>(run.replica.connection())
            .expect("instruction")
    };
    run.store(1, 20.0);
    assert_eq!(told(&mut run), (Some(7.0), true));
    run.rinse_all();
    for (tube, reading) in [10.0, 20.0, 30.0].into_iter().enumerate() {
        run.weigh(tube, 1, reading);
    }
    assert_eq!(told(&mut run), (Some(20.0), false));
}
