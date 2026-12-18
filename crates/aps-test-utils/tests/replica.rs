//! The replica keeps the server's tables to the server's deliveries.

use aps::{
    TableKind, asset_models, catalog_function_parameters, catalog_functions,
    model_property_declarations, model_property_values, origin_presences,
    procedure_template_argument_values, procedure_template_call_bindings,
    procedure_template_parameters, procedure_template_rule_reads, procedure_template_rules,
    procedure_template_statements, procedure_template_step_alternatives,
    procedure_template_step_edges, procedure_template_steps, procedure_template_variables,
    procedure_templates, resources, unit_rules, value_declarations, value_kinds, values,
};
use aps_authz_resource_kind::ResourceKind;
use aps_public_value_storage::ValueStorage;
use aps_test_utils::{CallerKind, Replica, Tenant};
use diesel::{
    ExpressionMethods, QueryDsl, QueryResult, RunQueryDsl, SqliteConnection, insert_into,
    result::{DatabaseErrorKind, Error},
    sql_query, update,
};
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
fn users_arrive_only_from_the_server() {
    for kind in [CallerKind::Authenticated, CallerKind::BotInstallation, CallerKind::Delegated] {
        let mut replica = Replica::for_kind(kind);
        let user = Uuid::new_v4();
        replica.act_as(Some(user));
        assert!(replica.write(|connection| insert_user(connection, user)).is_err());
        replica.deliver(|connection| insert_user(connection, user)).expect("delivered user");
    }
}

fn assert_foreign_key(error: Error) {
    assert!(
        matches!(error, Error::DatabaseError(DatabaseErrorKind::ForeignKeyViolation, _)),
        "{error}"
    );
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
    let mut replica = Replica::new();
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
) -> QueryResult<Uuid> {
    let declaration = Uuid::new_v4();
    let organization = tenant.organization();
    insert_into(value_declarations::table)
        .values((
            value_declarations::namespace_id.eq(tenant.namespace()),
            value_declarations::id.eq(declaration),
            value_declarations::organization_namespace_id.eq(organization.namespace_id),
            value_declarations::organization_id.eq(organization.id),
            value_declarations::resource_namespace_id.eq(tenant.namespace()),
            value_declarations::resource_id.eq(resource),
            value_declarations::table_name_id.eq(table),
            value_declarations::value_kind_id.eq(kind),
            value_declarations::storage_id.eq(storage),
            value_declarations::minimum_float.eq((kind == "number").then_some(1.0)),
            value_declarations::maximum_float.eq((kind == "number").then_some(100.0)),
            value_declarations::maximum_length.eq((storage == ValueStorage::Text).then_some(4096)),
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
    )?;
    insert_into(model_property_declarations::table)
        .values((
            model_property_declarations::namespace_id.eq(tenant.namespace()),
            model_property_declarations::id.eq(declaration),
            model_property_declarations::model_namespace_id.eq(tenant.namespace()),
            model_property_declarations::model_id.eq(model),
            model_property_declarations::name.eq(kind),
        ))
        .execute(connection)?;
    Ok(declaration)
}

enum Payload<'a> {
    Text(&'a str),
    Identifier(Uuid),
    Point(&'a GeographyValue),
    Asset(Uuid),
}

fn store_property(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    model: Uuid,
    declaration: Uuid,
    payload: Payload<'_>,
) -> QueryResult<Uuid> {
    let value = Uuid::new_v4();
    let organization = tenant.organization();
    let (kind, storage, maximum_length) = value_declarations::table
        .find((tenant.namespace(), declaration))
        .select((
            value_declarations::value_kind_id,
            value_declarations::storage_id,
            value_declarations::maximum_length,
        ))
        .first::<(String, ValueStorage, Option<i32>)>(connection)?;
    let (text, identifier, point, asset) = match payload {
        Payload::Text(text) => (Some(text), None, None, None),
        Payload::Identifier(identifier) => (None, Some(identifier), None, None),
        Payload::Point(point) => (None, None, Some(point), None),
        Payload::Asset(asset) => (None, None, None, Some(asset)),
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
            values::declaration_resource_namespace_id.eq(tenant.namespace()),
            values::declaration_resource_id.eq(model),
            values::value_kind_id.eq(kind),
            values::storage_id.eq(storage),
            values::maximum_length.eq(maximum_length),
            values::text_value.eq(text),
            values::uuid_value.eq(identifier),
            values::point_value.eq(point),
            values::bound_asset_model_namespace_id.eq(asset.map(|_| tenant.namespace())),
            values::bound_asset_model_id.eq(asset.map(|_| model)),
            values::bound_asset_namespace_id.eq(asset.map(|_| tenant.namespace())),
            values::bound_asset_id.eq(asset),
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
            model_property_values::declaration_model_id.eq(model),
        ))
        .execute(connection)?;
    Ok(value)
}

#[test]
fn t1_kinds_name_their_storage() {
    let (mut replica, tenant, model) = lookup_replica();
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
    assert_foreign_key(
        replica
            .deliver(|connection| {
                insert_property(connection, &tenant, model, "uuid", ValueStorage::Text)
            })
            .expect_err("wrong storage"),
    );
}

#[test]
fn t2_later_kind_uses_text_storage() {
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
            .find((tenant.namespace(), value))
            .select(values::text_value)
            .first::<Option<String>>(replica.connection())
            .expect("text")
            .as_deref(),
        Some("ABC-123")
    );
}

#[test]
fn t4_external_identifier_is_not_an_asset_reference() {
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
            .find((tenant.namespace(), value))
            .select(values::uuid_value)
            .first::<Option<Uuid>>(replica.connection())
            .expect("identifier"),
        Some(identifier)
    );
    assert_foreign_key(
        replica
            .deliver(|connection| {
                let declaration =
                    insert_property(connection, &tenant, model, "asset", ValueStorage::Asset)?;
                update(value_declarations::table.find((tenant.namespace(), declaration)))
                    .set((
                        value_declarations::asset_model_namespace_id.eq(tenant.namespace()),
                        value_declarations::asset_model_id.eq(model),
                        value_declarations::role_id.eq("input"),
                        value_declarations::requires_asset.eq(true),
                    ))
                    .execute(connection)?;
                store_property(connection, &tenant, model, declaration, Payload::Asset(identifier))
            })
            .expect_err("missing asset"),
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
    )?;
    insert_into(procedure_template_variables::table)
        .values((
            procedure_template_variables::namespace_id.eq(tenant.namespace()),
            procedure_template_variables::id.eq(variable),
            procedure_template_variables::procedure_template_namespace_id.eq(tenant.namespace()),
            procedure_template_variables::procedure_template_id.eq(template),
            procedure_template_variables::name.eq(name),
            procedure_template_variables::direction_id.eq("input"),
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

fn insert_rule_read(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    kind: &str,
    storage: ValueStorage,
) -> QueryResult<RuleRead> {
    let parent = insert_template(connection, tenant, "stored kind")?;
    let child = insert_template(connection, tenant, "consumer")?;
    let child_variable = insert_variable(connection, tenant, child, "argument", kind, storage)?;
    update(procedure_templates::table.find((tenant.namespace(), child)))
        .set(procedure_templates::state_id.eq("published"))
        .execute(connection)?;
    insert_variable(connection, tenant, parent, "stored", kind, storage)?;
    let readable =
        insert_variable(connection, tenant, parent, "readable", "boolean", ValueStorage::Boolean)?;
    update(value_declarations::table.find((tenant.namespace(), readable)))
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
            procedure_template_rule_reads::rule_namespace_id.eq(tenant.namespace()),
            procedure_template_rule_reads::rule_id.eq(rule),
            procedure_template_rule_reads::name.eq("stored"),
        ))
        .execute(connection)?;
    insert_into(procedure_template_steps::table)
        .values((
            procedure_template_steps::namespace_id.eq(tenant.namespace()),
            procedure_template_steps::id.eq(step),
            procedure_template_steps::organization_namespace_id.eq(organization.namespace_id),
            procedure_template_steps::organization_id.eq(organization.id),
            procedure_template_steps::parent_template_namespace_id.eq(tenant.namespace()),
            procedure_template_steps::parent_template_id.eq(parent),
            procedure_template_steps::name.eq("inspect"),
            procedure_template_steps::position.eq(0),
            procedure_template_steps::failure_rule_namespace_id.eq(tenant.namespace()),
            procedure_template_steps::failure_rule_id.eq(rule),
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
        "Failure rule of step inspect of procedure template stored kind reads stored, whose kind no rule reads",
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
            update(procedure_template_rules::table.find((tenant.namespace(), rule.rule)))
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

#[test]
fn t5_point_is_stored_but_not_read_by_rules() {
    let (mut replica, tenant, model) = lookup_replica();
    let point = GeographyValue(Geometry::Point(Point::new(9.0, 45.0)));
    let (value, rule) = replica
        .deliver(|connection| {
            let declaration =
                insert_property(connection, &tenant, model, "point", ValueStorage::Point)?;
            let value =
                store_property(connection, &tenant, model, declaration, Payload::Point(&point))?;
            Ok((value, insert_rule_read(connection, &tenant, "point", ValueStorage::Point)?))
        })
        .expect("point and rule");
    assert_eq!(
        values::table
            .find((tenant.namespace(), value))
            .select(values::point_value)
            .first::<Option<GeographyValue>>(replica.connection())
            .expect("point"),
        Some(point)
    );
    assert_publication_refused(&mut replica, &tenant, &rule);
}

#[test]
fn t6_uuid_is_stored_but_not_read_by_rules() {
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
            Ok((value, insert_rule_read(connection, &tenant, "uuid", ValueStorage::Uuid)?))
        })
        .expect("identifier and rule");
    assert_eq!(
        values::table
            .find((tenant.namespace(), value))
            .select(values::uuid_value)
            .first::<Option<Uuid>>(replica.connection())
            .expect("identifier"),
        Some(identifier)
    );
    assert_publication_refused(&mut replica, &tenant, &rule);
}

#[test]
fn t400_json_uses_text_storage() {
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

#[test]
fn t401_json_properties_and_fixed_arguments_are_not_rule_inputs() {
    let (mut replica, tenant, model) = lookup_replica();
    let document = r#"{"gradient":[10,20]}"#;
    let (property, argument, rule) = replica
        .deliver(|connection| {
            let declaration =
                insert_property(connection, &tenant, model, "json", ValueStorage::Text)?;
            let property =
                store_property(connection, &tenant, model, declaration, Payload::Text(document))?;
            let rule = insert_rule_read(connection, &tenant, "json", ValueStorage::Text)?;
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
                    values::declaration_resource_namespace_id.eq(tenant.namespace()),
                    values::declaration_resource_id.eq(rule.child),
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
    for identifier in [property, argument] {
        assert_eq!(
            values::table
                .find((tenant.namespace(), identifier))
                .select(values::text_value)
                .first::<Option<String>>(replica.connection())
                .expect("JSON")
                .as_deref(),
            Some(document)
        );
    }
    assert_publication_refused(&mut replica, &tenant, &rule);
}

#[test]
fn t402_origin_presences_include_hidden() {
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

#[test]
fn t403_catalog_functions_state_their_use() {
    let mut replica = Replica::new();
    for usage in ["constraint", "derived", "recipe_condition", "containment_condition"] {
        replica
            .deliver(|connection| {
                insert_into(catalog_functions::table)
                    .values((
                        catalog_functions::id.eq(usage),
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

fn insert_parameter(connection: &mut SqliteConnection) -> QueryResult<(Uuid, Uuid)> {
    let namespace =
        "bc3cf2e2-768c-4af9-bf86-65f23378a212".parse::<Uuid>().expect("catalog namespace");
    let identifier = Uuid::new_v4();
    insert_into(catalog_functions::table)
        .values((
            catalog_functions::id.eq("bounded_count"),
            catalog_functions::result_kind_id.eq("boolean"),
            catalog_functions::use_id.eq("constraint"),
            catalog_functions::label.eq("Bounded count"),
            catalog_functions::description.eq("Accepts a count."),
        ))
        .execute(connection)?;
    insert_into(value_declarations::table)
        .values((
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
            catalog_function_parameters::namespace_id.eq(namespace),
            catalog_function_parameters::id.eq(identifier),
            catalog_function_parameters::catalog_function_id.eq("bounded_count"),
            catalog_function_parameters::position.eq(1),
            catalog_function_parameters::name.eq("count"),
            catalog_function_parameters::label.eq("Count"),
            catalog_function_parameters::description.eq("A positive count."),
            catalog_function_parameters::unit_rule_id.eq("any"),
        ))
        .execute(connection)?;
    Ok((namespace, identifier))
}

#[test]
fn t404_only_number_parameters_hold_number_bounds() {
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
    let variable = insert_variable(connection, tenant, template, name, kind, storage)?;
    update(value_declarations::table.find((tenant.namespace(), variable)))
        .set((
            value_declarations::asset_model_namespace_id.eq(tenant.namespace()),
            value_declarations::asset_model_id.eq(model),
            value_declarations::role_id.eq("input"),
            value_declarations::requires_asset.eq((!collection).then_some(false)),
            value_declarations::minimum_count.eq(collection.then_some(0)),
            value_declarations::maximum_count.eq(collection.then_some(8)),
            value_declarations::shortfall_fails.eq(collection.then_some(false)),
        ))
        .execute(connection)?;
    Ok(variable)
}

fn insert_call_binding(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    step: Uuid,
    parent: Uuid,
    child: Uuid,
    input: Uuid,
    batch: Uuid,
) -> QueryResult<usize> {
    let organization = tenant.organization();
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
            procedure_template_call_bindings::child_variable_namespace_id.eq(tenant.namespace()),
            procedure_template_call_bindings::child_variable_id.eq(input),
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
    let parent = insert_template(connection, tenant, "load")?;
    let child = insert_template(connection, tenant, "load consumer")?;
    let input = insert_asset_variable(connection, tenant, child, model, "input", true)?;
    publish_template(connection, tenant, child)?;
    let batch = insert_asset_variable(connection, tenant, parent, model, "batch", true)?;
    let steps = [Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4()];
    let organization = tenant.organization();
    for (position, step) in (0_i32..).zip(steps) {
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
                procedure_template_steps::for_each_variable_namespace_id.eq(tenant.namespace()),
                procedure_template_steps::for_each_variable_id.eq(batch),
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
        insert_call_binding(connection, tenant, step, parent, child, input, batch)?;
    }
    Ok(LoadTemplate { parent, child, input, batch, steps })
}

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

#[test]
fn t150_collection_callees_bind_exactly_one_input() {
    for count in [0, 2] {
        let (mut replica, tenant, model) = lookup_replica();
        let fixture = replica
            .deliver(|connection| insert_load_template(connection, &tenant, model))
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
                        input,
                        fixture.batch,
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
                    fixture.input,
                    fixture.batch,
                )
            })
            .expect("one input");
        replica
            .write(|connection| publish_template(connection, &tenant, fixture.parent))
            .expect("one flow input");
    }
}

#[test]
fn t151_load_input_models_accept_the_batch_model() {
    for descendant in [false, true] {
        let (mut replica, tenant, model) = lookup_replica();
        let fixture = replica
            .deliver(|connection| insert_load_template(connection, &tenant, model))
            .expect("load");
        let other_model = Uuid::new_v4();
        replica
            .deliver(|connection| {
                insert_resource(connection, &tenant, other_model)?;
                let organization = tenant.organization();
                let project = tenant.project();
                insert_into(asset_models::table)
                    .values((
                        asset_models::namespace_id.eq(tenant.namespace()),
                        asset_models::id.eq(other_model),
                        asset_models::organization_namespace_id.eq(organization.namespace_id),
                        asset_models::organization_id.eq(organization.id),
                        asset_models::project_namespace_id.eq(project.namespace_id),
                        asset_models::project_id.eq(project.id),
                        asset_models::table_name_id.eq(TableKind::AssetModels),
                        asset_models::name.eq("other model"),
                        asset_models::parent_model_namespace_id
                            .eq(descendant.then_some(tenant.namespace())),
                        asset_models::parent_model_id.eq(descendant.then_some(model)),
                        asset_models::parent_model_organization_namespace_id
                            .eq(descendant.then_some(organization.namespace_id)),
                        asset_models::parent_model_organization_id
                            .eq(descendant.then_some(organization.id)),
                    ))
                    .execute(connection)?;
                update(value_declarations::table.find((tenant.namespace(), fixture.input)))
                    .set(value_declarations::asset_model_id.eq(other_model))
                    .execute(connection)
            })
            .expect("unrelated input model");
        assert_message(
            replica
                .write(|connection| publish_template(connection, &tenant, fixture.parent))
                .expect_err("unrelated model"),
            "binds a load input whose element model does not hold the model of the batch",
        );
        replica
            .deliver(|connection| {
                update(value_declarations::table.find((tenant.namespace(), fixture.input)))
                    .set(value_declarations::asset_model_id.eq(if descendant {
                        model
                    } else {
                        other_model
                    }))
                    .execute(connection)?;
                update(value_declarations::table.find((tenant.namespace(), fixture.batch)))
                    .set(value_declarations::asset_model_id.eq(other_model))
                    .execute(connection)
            })
            .expect("equal or ancestor input model");
        replica
            .write(|connection| publish_template(connection, &tenant, fixture.parent))
            .expect("compatible model");
    }
}

#[test]
fn t152_load_input_roles_are_compatible() {
    let (mut replica, tenant, model) = lookup_replica();
    let fixture = replica
        .deliver(|connection| insert_load_template(connection, &tenant, model))
        .expect("load");
    replica
        .deliver(|connection| {
            update(value_declarations::table.find((tenant.namespace(), fixture.input)))
                .set(value_declarations::role_id.eq("instrument"))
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
            update(value_declarations::table.find((tenant.namespace(), fixture.input)))
                .set(value_declarations::role_id.eq("input"))
                .execute(connection)
        })
        .expect("input role");
    replica
        .write(|connection| publish_template(connection, &tenant, fixture.parent))
        .expect("compatible role");
}

#[test]
fn t386_holder_chains_are_acyclic() {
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
                    update(value_declarations::table.find((tenant.namespace(), other)))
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
                update(value_declarations::table.find((tenant.namespace(), holder)))
                    .set((
                        value_declarations::placed_into_declaration_namespace_id
                            .eq(tenant.namespace()),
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
                update(value_declarations::table.find((tenant.namespace(), holder)))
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

#[test]
fn t385_holders_are_asset_variables_of_one_template() {
    let (mut replica, tenant, model) = lookup_replica();
    let (template, samples, rotor, scalar, foreign) = replica
        .deliver(|connection| {
            let template = insert_template(connection, &tenant, "centrifugation")?;
            let other = insert_template(connection, &tenant, "other")?;
            let rotor =
                insert_asset_variable(connection, &tenant, template, model, "rotor", false)?;
            let samples =
                insert_asset_variable(connection, &tenant, template, model, "samples", true)?;
            let scalar = insert_variable(
                connection,
                &tenant,
                template,
                "spun",
                "boolean",
                ValueStorage::Boolean,
            )?;
            let foreign = insert_asset_variable(connection, &tenant, other, model, "rotor", false)?;
            Ok((template, samples, rotor, scalar, foreign))
        })
        .expect("holder fixture");
    let place_into = |connection: &mut SqliteConnection, holder: Uuid| {
        update(value_declarations::table.find((tenant.namespace(), samples)))
            .set((
                value_declarations::placed_into_declaration_namespace_id.eq(tenant.namespace()),
                value_declarations::placed_into_declaration_id.eq(holder),
            ))
            .execute(connection)
    };
    assert_foreign_key(
        replica.deliver(|connection| place_into(connection, scalar)).expect_err("scalar holder"),
    );
    replica.deliver(|connection| place_into(connection, foreign)).expect("foreign holder");
    assert_message(
        replica
            .write(|connection| publish_template(connection, &tenant, template))
            .expect_err("foreign holder"),
        "holder variable belongs to another template",
    );
    replica.deliver(|connection| place_into(connection, rotor)).expect("own holder");
    replica
        .write(|connection| publish_template(connection, &tenant, template))
        .expect("own holder");
}

fn insert_pause_resume(
    connection: &mut SqliteConnection,
    tenant: &Tenant,
    fixture: &LoadTemplate,
) -> QueryResult<(Uuid, Uuid)> {
    let pause = insert_statement(
        connection,
        tenant,
        fixture.parent,
        Some(fixture.steps[0]),
        "pause",
        "step",
        None,
        Some(fixture.steps[1]),
    )?;
    let resume = insert_statement(
        connection,
        tenant,
        fixture.parent,
        Some(fixture.steps[0]),
        "resume",
        "step",
        None,
        Some(fixture.steps[2]),
    )?;
    Ok((pause, resume))
}

#[test]
fn t64_statement_payload_matches_its_action() {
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
                        "pause",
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
                "pause",
                "instruction",
                Some("Store samples"),
                None,
            )?;
            insert_statement(
                connection,
                &tenant,
                fixture.parent,
                None,
                "resume",
                "step",
                None,
                Some(fixture.steps[1]),
            )
        })
        .expect("instruction and step payloads");
}

#[test]
fn t65_only_pause_declares_loss() {
    let (mut replica, tenant, model) = lookup_replica();
    let fixture = replica
        .deliver(|connection| insert_load_template(connection, &tenant, model))
        .expect("load");
    for case in ["failure", "resume"] {
        assert_message(
            replica
                .deliver(|connection| {
                    insert_statement(
                        connection,
                        &tenant,
                        fixture.parent,
                        None,
                        case,
                        "lost",
                        None,
                        None,
                    )
                })
                .expect_err("lost outside pause"),
            "procedure_template_statements_lost_pause",
        );
    }
    replica
        .deliver(|connection| {
            insert_statement(connection, &tenant, fixture.parent, None, "pause", "lost", None, None)
        })
        .expect("lost pause");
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
                    "pause",
                    "nothing",
                    None,
                    None,
                )?;
            }
            for case in ["pause", "failure", "resume"] {
                insert_statement(
                    connection,
                    &tenant,
                    fixture.parent,
                    covered,
                    case,
                    "nothing",
                    None,
                    None,
                )?;
            }
            Ok(())
        })
        .expect("distinct cases");
    let error = replica
        .deliver(|connection| {
            insert_statement(
                connection,
                &tenant,
                fixture.parent,
                covered,
                "pause",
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

#[test]
fn t66_template_statements_are_unique_by_case() {
    assert_unique_statement(false);
}

#[test]
fn t67_step_statements_are_unique_by_case() {
    assert_unique_statement(true);
}

#[test]
fn t68_statement_steps_belong_to_the_template() {
    let (mut replica, tenant, model) = lookup_replica();
    let (fixture, foreign) = replica
        .deliver(|connection| {
            Ok((
                insert_load_template(connection, &tenant, model)?,
                insert_load_template(connection, &tenant, model)?,
            ))
        })
        .expect("two templates");
    for (covered, action) in
        [(foreign.steps[0], fixture.steps[1]), (fixture.steps[0], foreign.steps[1])]
    {
        assert_foreign_key(
            replica
                .deliver(|connection| {
                    insert_statement(
                        connection,
                        &tenant,
                        fixture.parent,
                        Some(covered),
                        "pause",
                        "step",
                        None,
                        Some(action),
                    )
                })
                .expect_err("foreign step"),
        );
    }
    replica
        .deliver(|connection| insert_pause_resume(connection, &tenant, &fixture))
        .expect("own steps");
}

#[test]
fn t70_explicit_no_action_satisfies_a_case() {
    let (mut replica, tenant, model) = lookup_replica();
    let fixture = replica
        .deliver(|connection| {
            let fixture = insert_load_template(connection, &tenant, model)?;
            for case in ["pause", "failure", "resume"] {
                insert_statement(
                    connection,
                    &tenant,
                    fixture.parent,
                    None,
                    case,
                    "nothing",
                    None,
                    None,
                )?;
            }
            Ok(fixture)
        })
        .expect("explicit no action");
    replica
        .write(|connection| publish_template(connection, &tenant, fixture.parent))
        .expect("stated cases");
}

#[test]
fn t71_statement_steps_iterate_the_covered_collection() {
    let (mut replica, tenant, model) = lookup_replica();
    let fixture = replica
        .deliver(|connection| {
            let fixture = insert_load_template(connection, &tenant, model)?;
            insert_pause_resume(connection, &tenant, &fixture)?;
            let other = insert_asset_variable(
                connection,
                &tenant,
                fixture.parent,
                model,
                "other collection",
                true,
            )?;
            update(procedure_template_steps::table.find((tenant.namespace(), fixture.steps[1])))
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
            update(procedure_template_steps::table.find((tenant.namespace(), fixture.steps[1])))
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

#[test]
fn t72_statement_steps_have_no_edges() {
    let (mut replica, tenant, model) = lookup_replica();
    let fixture = replica
        .deliver(|connection| {
            let fixture = insert_load_template(connection, &tenant, model)?;
            insert_pause_resume(connection, &tenant, &fixture)?;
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

#[test]
fn t73_statements_do_not_cover_their_action_step() {
    let (mut replica, tenant, model) = lookup_replica();
    let (fixture, pause) = replica
        .deliver(|connection| {
            let fixture = insert_load_template(connection, &tenant, model)?;
            let (pause, _) = insert_pause_resume(connection, &tenant, &fixture)?;
            update(procedure_template_statements::table.find((tenant.namespace(), pause)))
                .set(procedure_template_statements::step_id.eq(fixture.steps[1]))
                .execute(connection)?;
            Ok((fixture, pause))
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
            update(procedure_template_statements::table.find((tenant.namespace(), pause)))
                .set(procedure_template_statements::step_id.eq(fixture.steps[0]))
                .execute(connection)
        })
        .expect("distinct covered step");
    replica
        .write(|connection| publish_template(connection, &tenant, fixture.parent))
        .expect("action outside coverage");
}

#[test]
fn t431_stored_samples_are_taken_out_by_a_step() {
    for action in ["instruction", "nothing"] {
        let (mut replica, tenant, model) = lookup_replica();
        let (fixture, resume) = replica
            .deliver(|connection| {
                let fixture = insert_load_template(connection, &tenant, model)?;
                let (_, resume) = insert_pause_resume(connection, &tenant, &fixture)?;
                update(procedure_template_statements::table.find((tenant.namespace(), resume)))
                    .set((
                        procedure_template_statements::action_id.eq(action),
                        procedure_template_statements::instruction
                            .eq((action == "instruction").then_some("Take out samples")),
                        procedure_template_statements::statement_step_namespace_id.eq(None::<Uuid>),
                        procedure_template_statements::statement_step_id.eq(None::<Uuid>),
                    ))
                    .execute(connection)?;
                Ok((fixture, resume))
            })
            .expect("resume without a step");
        assert_message(
            replica
                .write(|connection| publish_template(connection, &tenant, fixture.parent))
                .expect_err("resume without a step"),
            "and names no step to take them out",
        );
        replica
            .deliver(|connection| {
                update(procedure_template_statements::table.find((tenant.namespace(), resume)))
                    .set((
                        procedure_template_statements::action_id.eq("step"),
                        procedure_template_statements::instruction.eq(None::<String>),
                        procedure_template_statements::statement_step_namespace_id
                            .eq(tenant.namespace()),
                        procedure_template_statements::statement_step_id.eq(fixture.steps[2]),
                    ))
                    .execute(connection)
            })
            .expect("resume step");
        replica
            .write(|connection| publish_template(connection, &tenant, fixture.parent))
            .expect("step takes samples out");
    }
}

#[test]
fn t377_model_property_names_are_unique() {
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

#[test]
fn t378_descendants_inherit_property_names() {
    let (mut replica, tenant, model) = lookup_replica();
    let descendant = Uuid::new_v4();
    replica
        .deliver(|connection| {
            insert_property(connection, &tenant, model, "boolean", ValueStorage::Boolean)?;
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
            .deliver(|connection| {
                insert_property(connection, &tenant, descendant, "boolean", ValueStorage::Boolean)
            })
            .expect_err("inherited property name"),
        "property name is already inherited",
    );
}

#[test]
fn t607_unit_rules_are_declared_lookup_rows() {
    let mut replica = Replica::new();
    assert_eq!(
        unit_rules::table
            .order(unit_rules::id)
            .select(unit_rules::id)
            .load::<String>(replica.connection())
            .expect("unit rules"),
        ["any", "parameter", "product", "unit"]
    );
    let key = replica.deliver(insert_parameter).expect("parameter with a declared rule");
    assert_foreign_key(
        replica
            .deliver(|connection| {
                update(catalog_function_parameters::table.find(key))
                    .set(catalog_function_parameters::unit_rule_id.eq("undeclared"))
                    .execute(connection)
            })
            .expect_err("undeclared unit rule"),
    );
}
