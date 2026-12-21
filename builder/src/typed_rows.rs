//! The `TypedRows` trait of the sink crate, which writes and reads the rows of
//! the typed procedure, template and asset tables a runner knows only by
//! `table_name_id`, with the `ProcedureColumns` and `AssetColumns` it inserts
//! rows from, whose identities are the key structs of the tables they name.

use proc_macro2::{Ident, TokenStream};
use quote::{format_ident, quote};
use sql_traits::prelude::{
    ColumnLike, DatabaseLike, ForeignKeyLike, IdentifierCase, ParserDB, TableLike,
};
use sqlparser::ast::CreateTable;
use synql::prelude::*;

use crate::shape::{self, SqlType};

/// Root of the asset tables.
const ASSETS_TABLE_NAME: &str = "assets";
/// Root of the asset model tables.
const ASSET_MODELS_TABLE_NAME: &str = "asset_models";
/// Root of every table with a row in `resources`.
const RESOURCES_TABLE_NAME: &str = "resources";
/// Organizations holding resources.
const ORGANIZATIONS_TABLE_NAME: &str = "organizations";
/// Root of the procedure tables.
const PROCEDURES_TABLE_NAME: &str = "procedures";
/// Root of the procedure template tables.
const PROCEDURE_TEMPLATES_TABLE_NAME: &str = "procedure_templates";
/// Steps of the procedure templates.
const PROCEDURE_TEMPLATE_STEPS_TABLE_NAME: &str = "procedure_template_steps";
/// Assets bound to the slots of procedures.
const PROCEDURE_ASSETS_TABLE_NAME: &str = "procedure_assets";

/// The paths, in the sink crate, of the key structs `ProcedureColumns` and
/// `AssetColumns` hold.
struct Keys {
    /// Key of `resources`, which a project is.
    resource: TokenStream,
    /// Key of `organizations`.
    organization: TokenStream,
    /// Key of `procedures`.
    procedure: TokenStream,
    /// Key of `procedure_templates`.
    procedure_template: TokenStream,
    /// Key of `procedure_template_steps`.
    procedure_template_step: TokenStream,
    /// Key of `procedure_assets`.
    procedure_asset: TokenStream,
    /// Key of `assets`.
    asset: TokenStream,
    /// Key of `asset_models`.
    asset_model: TokenStream,
}

impl Keys {
    /// The key structs of the tables of `database`, as the crates of
    /// `workspace` hold them.
    fn of(database: &ParserDB, workspace: &Workspace) -> Result<Self, synql::Error> {
        let path = |name: &str| -> Result<TokenStream, synql::Error> {
            let table = shape::named(database, name)?;
            let crate_ident = table.crate_ident(workspace);
            let key_ident = format_ident!("{}Key", table.table_singular_camel_name());
            Ok(quote! { crate::#crate_ident::#key_ident })
        };
        Ok(Self {
            resource: path(RESOURCES_TABLE_NAME)?,
            organization: path(ORGANIZATIONS_TABLE_NAME)?,
            procedure: path(PROCEDURES_TABLE_NAME)?,
            procedure_template: path(PROCEDURE_TEMPLATES_TABLE_NAME)?,
            procedure_template_step: path(PROCEDURE_TEMPLATE_STEPS_TABLE_NAME)?,
            procedure_asset: path(PROCEDURE_ASSETS_TABLE_NAME)?,
            asset: path(ASSETS_TABLE_NAME)?,
            asset_model: path(ASSET_MODELS_TABLE_NAME)?,
        })
    }
}

/// How a key is held where a pair of columns is written from it.
#[derive(Clone, Copy)]
enum Held {
    /// A key the columns take as they are.
    Required,
    /// A key the nullable columns take wrapped in `Some`.
    Wrapped,
    /// An `Option` of a key, which the nullable columns take field by field.
    Optional,
}

/// The setters of the columns `<prefix>namespace_id` and `<prefix>id` of the
/// table module `table_module` from the key `key`.
fn pair_setters(
    table_module: &TokenStream,
    prefix: &str,
    key: &TokenStream,
    held: Held,
) -> TokenStream {
    let namespace = format_ident!("{prefix}namespace_id");
    let id = format_ident!("{prefix}id");
    let (namespace_value, id_value) = match held {
        Held::Required => (quote! { #key.namespace_id }, quote! { #key.id }),
        Held::Wrapped => (quote! { Some(#key.namespace_id) }, quote! { Some(#key.id) }),
        Held::Optional => {
            (
                quote! { #key.as_ref().map(|key| key.namespace_id) },
                quote! { #key.as_ref().map(|key| key.id) },
            )
        }
    };
    quote! {
        .set_column::<#table_module::#namespace>(#namespace_value)
        .set_column::<#table_module::#id>(#id_value)
    }
}

/// The field of a key struct the column named `name` holds, when it is one
/// half of a pair.
fn key_field(name: &str) -> TokenStream {
    if name.ends_with("namespace_id") {
        quote! { namespace_id }
    } else {
        quote! { id }
    }
}

/// A shaped column the generated code reads or writes as a
/// `procedure_like::rows::ColumnValue`.
struct ValueColumn {
    /// Column name.
    name: String,
    /// Column identifier in its table module.
    ident: Ident,
    /// Rust type of a non-null value.
    rust_type: TokenStream,
    /// Whether the column admits `NULL`.
    nullable: bool,
}

impl ValueColumn {
    /// The column of `table` named `name`.
    ///
    /// # Panics
    ///
    /// Panics if `table` has no column of that name.
    fn of(
        table: &CreateTable,
        name: &str,
        sql_type: SqlType,
        database: &ParserDB,
    ) -> Result<Self, synql::Error> {
        let column = table
            .column(name, database, IdentifierCase::AsWritten)?
            .unwrap_or_else(|| panic!("`{}` has no column `{name}`", table.table_name()));
        let rust_type = match sql_type {
            SqlType::DoublePrecision => quote! { f64 },
            SqlType::SmallInt => quote! { i16 },
            SqlType::GeographyPoint => quote! { ::sqlitegis::diesel::GeographyValue },
            SqlType::Uuid => quote! { ::rosetta_uuid::Uuid },
        };
        Ok(Self {
            name: name.to_owned(),
            ident: column.column_snake_ident(),
            rust_type,
            nullable: column.is_nullable(database)?,
        })
    }
}

/// A typed table whose shaped columns `typed_values` reads, and, for a typed
/// procedure table, `set_measurements` writes.
struct ShapedTable<'db> {
    /// The table.
    table: &'db CreateTable,
    /// Its shaped columns.
    columns: Vec<ValueColumn>,
}

/// An asset table `insert_produced_asset` inserts into.
struct AssetTable<'db> {
    /// The table.
    table: &'db CreateTable,
    /// The setters of the columns `AssetColumns` fills, from `resources` down
    /// to the table.
    setters: Vec<TokenStream>,
    /// The required columns of the table the caller's values fill.
    values: Vec<ValueColumn>,
}

/// The path of `table`'s module in the sink crate, which re-exports every
/// table module.
fn module(table: &CreateTable) -> TokenStream {
    let ident = table.table_snake_ident();
    quote! { crate::#ident }
}

/// The value of `value`, an `Option<ColumnValue>`, as the type of `column` of
/// the table named `table_name`, or the early return of the error.
fn converted(table_name: &str, column: &ValueColumn, value: &TokenStream) -> TokenStream {
    let name = &column.name;
    let rust_type = &column.rust_type;
    let present = quote! {
        ::procedure_like::rows::column_value::<#rust_type>(#table_name, #name, #value)
    };
    if column.nullable {
        quote! { #value.map(|#value| #present).transpose()? }
    } else {
        quote! {
            match #value {
                Some(#value) => #present?,
                None => return Err(::procedure_like::rows::TypedRowError::MissingValue {
                    table: #table_name,
                    column: #name,
                }),
            }
        }
    }
}

/// The setters of the `resources` and `procedures` columns `ProcedureColumns`
/// fills, as a chain on a builder of a typed procedure table named
/// `table_name`.
fn procedure_setters(table_name: &str) -> TokenStream {
    let variants = EnumVariant::from_labels([table_name]);
    let category = variants[0].ident();
    let resources = quote! { crate::resources };
    let procedures = quote! { crate::procedures };
    let key = quote! { columns.key };
    let organization = quote! { columns.organization };
    let project = quote! { columns.project };
    let pairs = [
        pair_setters(&resources, "", &key, Held::Required),
        pair_setters(&resources, "organization_", &organization, Held::Required),
        pair_setters(&resources, "parent_", &project, Held::Wrapped),
        pair_setters(&procedures, "organization_", &organization, Held::Required),
        pair_setters(&procedures, "project_", &project, Held::Required),
        pair_setters(
            &procedures,
            "procedure_template_",
            &quote! { columns.procedure_template },
            Held::Required,
        ),
        pair_setters(
            &procedures,
            "parent_procedure_",
            &quote! { columns.parent_procedure },
            Held::Optional,
        ),
        pair_setters(
            &procedures,
            "parent_template_",
            &quote! { columns.parent_template },
            Held::Optional,
        ),
        pair_setters(&procedures, "step_", &quote! { columns.step }, Held::Optional),
        pair_setters(
            &procedures,
            "root_procedure_",
            &quote! { columns.root_procedure },
            Held::Required,
        ),
        pair_setters(
            &procedures,
            "repeat_procedure_asset_",
            &quote! { columns.repeat_procedure_asset },
            Held::Optional,
        ),
    ];
    quote! {
        #(#pairs)*
        .set_column::<crate::resources::created_by_id>(Some(columns.created_by_id))
        .set_column::<crate::procedures::table_name_id>(crate::TableKind::#category)
        .set_column::<crate::procedures::status_id>(columns.status_id.clone())
        .set_column::<crate::procedures::planned_for>(columns.planned_for)
        .set_column::<crate::procedures::performed_by_id>(columns.performed_by_id)
        .try_set_column::<crate::procedures::started_at>(columns.started_at)?
        .try_set_column::<crate::procedures::ended_at>(columns.ended_at)?
        .try_set_column::<crate::procedures::note>(columns.note.clone())?
    }
}

/// The field of an organization key that `column` of `level` holds, when a
/// key of `level` into the table named `root`, or a table extending it,
/// pairs `column` with the referenced `organization_namespace_id` or
/// `organization_id` beside a host column `names_row` accepts.
fn owner_field(
    level: &CreateTable,
    column: &<ParserDB as DatabaseLike>::Column,
    root: &str,
    database: &ParserDB,
    names_row: impl Fn(&<ParserDB as DatabaseLike>::Column) -> Result<bool, synql::Error>,
) -> Result<Option<TokenStream>, synql::Error> {
    let root = shape::named(database, root)?;
    for key in column.foreign_keys(database)? {
        if key.host_table(database) != level {
            continue;
        }
        let referenced_table = key.referenced_table(database)?;
        if referenced_table != root && !referenced_table.is_descendant_of(database, root)? {
            continue;
        }
        let Some(referenced) = key.referenced_column_for_host_column(database, column)? else {
            continue;
        };
        if !matches!(referenced.column_name(), "organization_namespace_id" | "organization_id") {
            continue;
        }
        for host in key.host_columns(database)? {
            if names_row(host)? {
                return Ok(Some(key_field(referenced.column_name())));
            }
        }
    }
    Ok(None)
}

/// The field of `AssetColumns::model_organization` that `column` of `level`
/// holds, the organization owning the model of the asset.
fn model_organization_field(
    level: &CreateTable,
    column: &<ParserDB as DatabaseLike>::Column,
    database: &ParserDB,
) -> Result<Option<TokenStream>, synql::Error> {
    owner_field(level, column, ASSET_MODELS_TABLE_NAME, database, |host| {
        Ok((level.table_name() == ASSETS_TABLE_NAME
            && matches!(host.column_name(), "model_namespace_id" | "model_id"))
            || asset_model_field(level, host, database)?.is_some())
    })
}

/// The field of `ProcedureColumns::procedure_template_organization` that
/// `column` of `table` holds, the organization owning the procedure's
/// template.
fn template_organization_field(
    table: &CreateTable,
    column: &<ParserDB as DatabaseLike>::Column,
    database: &ParserDB,
) -> Result<Option<TokenStream>, synql::Error> {
    owner_field(table, column, PROCEDURE_TEMPLATES_TABLE_NAME, database, |host| {
        Ok(matches!(
            copied_procedure_column(table, host, database)?,
            Some("procedure_template_namespace_id" | "procedure_template_id")
        ))
    })
}

/// The column of `procedures` that `column` of `table` copies through a key
/// of `table` into `procedures`.
fn copied_procedure_column<'db>(
    table: &CreateTable,
    column: &'db <ParserDB as DatabaseLike>::Column,
    database: &'db ParserDB,
) -> Result<Option<&'db str>, synql::Error> {
    for key in column.foreign_keys(database)? {
        if key.host_table(database) != table
            || key.referenced_table(database)?.table_name() != PROCEDURES_TABLE_NAME
        {
            continue;
        }
        if let Some(referenced) = key.referenced_column_for_host_column(database, column)? {
            return Ok(Some(referenced.column_name()));
        }
    }
    Ok(None)
}

/// The field of `AssetColumns::model` that `column` of `level` holds, when a
/// key into `assets` pairs it with `assets.model_namespace_id` or
/// `assets.model_id`.
fn asset_model_field(
    level: &CreateTable,
    column: &<ParserDB as DatabaseLike>::Column,
    database: &ParserDB,
) -> Result<Option<TokenStream>, synql::Error> {
    for key in column.foreign_keys(database)? {
        if key.host_table(database) != level
            || key.referenced_table(database)?.table_name() != ASSETS_TABLE_NAME
        {
            continue;
        }
        if let Some(referenced) = key.referenced_column_for_host_column(database, column)?
            && matches!(referenced.column_name(), "model_namespace_id" | "model_id")
        {
            return Ok(Some(key_field(referenced.column_name())));
        }
    }
    Ok(None)
}

/// The asset table named by an asset model shape, with the setters of the
/// columns `AssetColumns` fills on it and its ancestors.
fn asset_table<'db>(
    table: &'db CreateTable,
    required: &[(String, SqlType)],
    database: &'db ParserDB,
) -> Result<AssetTable<'db>, synql::Error> {
    let table_name = table.table_name();
    let variants = EnumVariant::from_labels([table_name]);
    let category = variants[0].ident();
    let mut levels = table.ancestral_extended_tables_topological(database)?;
    levels.push(table);
    let mut setters = Vec::new();
    for level in levels {
        let level_module = module(level);
        let level_name = level.table_name();
        for column in level.columns(database)? {
            if column.is_filled_on_insert(database)? {
                continue;
            }
            let ident = column.column_snake_ident();
            let path = quote! { #level_module::#ident };
            let name = column.column_name();
            let field = key_field(name);
            let setter = match name {
                "namespace_id" | "id" if level_name == RESOURCES_TABLE_NAME => {
                    quote! { .set_column::<#path>(columns.key.#field) }
                }
                "organization_namespace_id" | "organization_id" => {
                    quote! { .set_column::<#path>(columns.organization.#field) }
                }
                "project_namespace_id" | "project_id" => {
                    quote! { .set_column::<#path>(columns.project.#field) }
                }
                "parent_namespace_id" | "parent_id" if level_name == RESOURCES_TABLE_NAME => {
                    quote! { .set_column::<#path>(Some(columns.project.#field)) }
                }
                "created_by_id" if level_name == RESOURCES_TABLE_NAME => {
                    quote! { .set_column::<#path>(Some(columns.created_by_id)) }
                }
                "table_name_id" if level_name == ASSETS_TABLE_NAME => {
                    quote! { .set_column::<#path>(crate::TableKind::#category) }
                }
                "model_namespace_id" | "model_id" if level_name == ASSETS_TABLE_NAME => {
                    quote! { .set_column::<#path>(columns.model.#field) }
                }
                "name" if level_name == ASSETS_TABLE_NAME => {
                    quote! { .try_set_column::<#path>(columns.name.clone())? }
                }
                "description" if level_name == ASSETS_TABLE_NAME => {
                    quote! { .try_set_column::<#path>(columns.description.clone())? }
                }
                _ => {
                    if let Some(field) = asset_model_field(level, column, database)? {
                        quote! { .set_column::<#path>(columns.model.#field) }
                    } else if let Some(field) = model_organization_field(level, column, database)? {
                        quote! { .set_column::<#path>(columns.model_organization.#field) }
                    } else {
                        continue;
                    }
                }
            };
            setters.push(setter);
        }
    }
    let mut values = Vec::new();
    for (name, sql_type) in required {
        let column = table
            .column(name, database, IdentifierCase::AsWritten)?
            .unwrap_or_else(|| panic!("`{table_name}` has no column `{name}`"));
        if matches!(name.as_str(), "organization_namespace_id" | "organization_id")
            || asset_model_field(table, column, database)?.is_some()
            || model_organization_field(table, column, database)?.is_some()
        {
            continue;
        }
        values.push(ValueColumn::of(table, name, *sql_type, database)?);
    }
    Ok(AssetTable { table, setters, values })
}

/// Sets `same_as` copies and the organization owning the template, and
/// leaves `status_id` to the server.
fn procedure_copy_setters(
    table: &CreateTable,
    database: &ParserDB,
) -> Result<Vec<TokenStream>, synql::Error> {
    let table_module = module(table);
    let mut setters = Vec::new();
    for column in table.columns(database)? {
        let value = if let Some(referenced) = copied_procedure_column(table, column, database)? {
            let field = key_field(referenced);
            match referenced {
                "namespace_id" | "id" | "status_id" => continue,
                "organization_namespace_id" | "organization_id" => {
                    quote! { columns.organization.#field }
                }
                "procedure_template_namespace_id" | "procedure_template_id" => {
                    quote! { columns.procedure_template.#field }
                }
                other => {
                    panic!(
                        "`{}` copies `procedures.{other}`, which `ProcedureColumns` does not hold",
                        table.table_name()
                    )
                }
            }
        } else if let Some(field) = template_organization_field(table, column, database)? {
            quote! { columns.procedure_template_organization.#field }
        } else {
            continue;
        };
        let ident = column.column_snake_ident();
        setters.push(quote! { .set_column::<#table_module::#ident>(#value) });
    }
    Ok(setters)
}

/// The arm of `insert_typed_procedure` for `table`.
fn insert_procedure_arm(
    table: &CreateTable,
    database: &ParserDB,
) -> Result<TokenStream, synql::Error> {
    let name = table.table_name();
    let table_module = module(table);
    let setters = procedure_setters(name);
    let copy_setters = procedure_copy_setters(table, database)?;
    Ok(quote! {
        #name => {
            let builder = <#table_module::table as ::diesel_builders::BuildableTable>::try_builder()?
                #setters
                #(#copy_setters)*;
            ::diesel_builders::Insert::insert(builder, self)?;
            Ok(())
        }
    })
}

/// The loop dispatching each of `values` to its arm in `arms`, refusing a
/// column of `table` no arm names.
fn value_loop(table: &str, arms: Vec<TokenStream>) -> TokenStream {
    if arms.is_empty() {
        return quote! {
            if let Some((column, _)) = values.first() {
                return Err(::procedure_like::rows::TypedRowError::UnknownColumn {
                    table: #table,
                    column: (*column).to_owned(),
                });
            }
        };
    }
    quote! {
        for (column, value) in values {
            match *column {
                #(#arms)*
                other => return Err(::procedure_like::rows::TypedRowError::UnknownColumn {
                    table: #table,
                    column: other.to_owned(),
                }),
            }
        }
    }
}

/// The arm of `set_measurements` for `procedure`.
fn set_measurements_arm(procedure: &ShapedTable<'_>) -> TokenStream {
    let name = procedure.table.table_name();
    let table_module = module(procedure.table);
    let value = quote! { value };
    let columns = procedure.columns.iter().map(|column| {
        let column_name = &column.name;
        let ident = &column.ident;
        let converted = converted(name, column, &value);
        quote! {
            #column_name => {
                let value = value.clone();
                let value = #converted;
                ::diesel::RunQueryDsl::execute(
                    ::diesel::update(
                        #table_module::table.filter(
                            #table_module::namespace_id
                                .eq(key.namespace_id)
                                .and(#table_module::id.eq(key.id)),
                        ),
                    )
                    .set(#table_module::#ident.eq(value)),
                    self,
                )?;
            }
        }
    });
    let value_loop = value_loop(name, columns.collect());
    quote! {
        #name => {
            #value_loop
            Ok(())
        }
    }
}

/// The arm of `typed_values` for `shaped`.
fn typed_values_arm(shaped: &ShapedTable<'_>) -> TokenStream {
    let name = shaped.table.table_name();
    let table_module = module(shaped.table);
    let values = shaped.columns.iter().map(|column| {
        let column_name = &column.name;
        let ident = &column.ident;
        let value = quote! {
            ::diesel_builders::GetColumnExt::get_column::<#table_module::#ident>(&row)
        };
        if column.nullable {
            quote! { (#column_name, #value.map(::procedure_like::rows::ColumnValue::from)) }
        } else {
            quote! { (#column_name, Some(::procedure_like::rows::ColumnValue::from(#value))) }
        }
    });
    let load = quote! {
        <(#table_module::namespace_id, (#table_module::id,)) as ::diesel_builders::LoadFirst<C>>::load_first(
            (key.namespace_id, (key.id,)),
            self,
        )?
    };
    if shaped.columns.is_empty() {
        return quote! {
            #name => {
                #load;
                Ok(Vec::new())
            }
        };
    }
    quote! {
        #name => {
            let row = #load;
            Ok(vec![#(#values),*])
        }
    }
}

/// The arm of `insert_produced_asset` for `asset`.
fn insert_asset_arm(asset: &AssetTable<'_>) -> TokenStream {
    let name = asset.table.table_name();
    let table_module = module(asset.table);
    let setters = &asset.setters;
    let slots = asset.values.iter().map(|column| format_ident!("{}_value", column.name));
    let slot_declarations = slots.clone().map(|slot| quote! { let mut #slot = None; });
    let matches = asset.values.iter().zip(slots.clone()).map(|(column, slot)| {
        let column_name = &column.name;
        let rust_type = &column.rust_type;
        quote! {
            #column_name => {
                #slot = Some(::procedure_like::rows::column_value::<#rust_type>(
                    #name,
                    #column_name,
                    value.clone(),
                )?);
            }
        }
    });
    let value_setters = asset.values.iter().zip(slots).map(|(column, slot)| {
        let column_name = &column.name;
        let ident = &column.ident;
        let value = if column.nullable {
            quote! { #slot }
        } else {
            quote! {
                #slot.ok_or(::procedure_like::rows::TypedRowError::MissingValue {
                    table: #name,
                    column: #column_name,
                })?
            }
        };
        quote! { .try_set_column::<#table_module::#ident>(#value)? }
    });
    let value_loop = value_loop(name, matches.collect());
    quote! {
        #name => {
            #(#slot_declarations)*
            #value_loop
            let builder = <#table_module::table as ::diesel_builders::BuildableTable>::try_builder()?
                #(#setters)*
                #(#value_setters)*;
            ::diesel_builders::Insert::insert(builder, self)?;
            Ok(())
        }
    }
}

/// The `ProcedureColumns` and `AssetColumns` structs, and the `TypedRows`
/// trait over `tables` with its implementation for every connection that
/// writes and reads all of their rows.
///
/// # Errors
///
/// Returns an error if a table or column cannot be looked up in `database`.
pub fn typed_rows(
    tables: &[&CreateTable],
    database: &ParserDB,
    workspace: &Workspace,
) -> Result<TokenStream, synql::Error> {
    let Keys {
        resource,
        organization,
        procedure,
        procedure_template,
        procedure_template_step,
        procedure_asset,
        asset,
        asset_model,
    } = Keys::of(database, workspace)?;
    let mut procedures = Vec::new();
    let mut templates = Vec::new();
    let mut assets: Vec<AssetTable<'_>> = Vec::new();
    for table in tables {
        if let Some(procedure) = shape::procedure_shape(table, database)? {
            let columns = procedure
                .measurements
                .iter()
                .map(|column| ValueColumn::of(table, &column.name, column.sql_type, database))
                .collect::<Result<_, _>>()?;
            procedures.push(ShapedTable { table, columns });
        } else if let Some(template) = shape::template_shape(table, database)? {
            let columns = template
                .setpoints
                .iter()
                .map(|column| ValueColumn::of(table, &column.name, column.sql_type, database))
                .collect::<Result<_, _>>()?;
            templates.push(ShapedTable { table, columns });
        } else if let Some(model) = shape::asset_model_shape(table, database)? {
            if assets.iter().any(|asset| asset.table.table_name() == model.asset_table_name) {
                continue;
            }
            let asset = shape::named(database, &model.asset_table_name)?;
            let required = model
                .required
                .iter()
                .map(|column| (column.name.clone(), column.sql_type))
                .collect::<Vec<_>>();
            assets.push(asset_table(asset, &required, database)?);
        }
    }
    let insert_procedure_arms = procedures
        .iter()
        .map(|procedure| insert_procedure_arm(procedure.table, database))
        .collect::<Result<Vec<_>, _>>()?;
    let set_measurements_arms = procedures.iter().map(set_measurements_arm);
    let typed_values_arms = procedures.iter().chain(&templates).map(typed_values_arm);
    let insert_asset_arms = assets.iter().map(insert_asset_arm);
    let mut bounds = Vec::new();
    for procedure in &procedures {
        let table_module = module(procedure.table);
        bounds.push(quote! {
            ::diesel_builders::TableBuilder<#table_module::table>:
                ::diesel_builders::Insert<C, ValidationError: Into<::procedure_like::rows::TypedRowError>>
        });
        for column in &procedure.columns {
            let ident = &column.ident;
            let rust_type = &column.rust_type;
            let value_type = if column.nullable {
                quote! { Option<#rust_type> }
            } else {
                quote! { #rust_type }
            };
            bounds.push(quote! {
                ::diesel::dsl::Update<
                    ::diesel::dsl::Filter<
                        #table_module::table,
                        ::diesel::dsl::And<
                            ::diesel::dsl::Eq<#table_module::namespace_id, ::rosetta_uuid::Uuid>,
                            ::diesel::dsl::Eq<#table_module::id, ::rosetta_uuid::Uuid>,
                        >,
                    >,
                    ::diesel::dsl::Eq<#table_module::#ident, #value_type>,
                >: ::diesel::query_dsl::methods::ExecuteDsl<C>
            });
        }
    }
    for shaped in procedures.iter().chain(&templates) {
        let table_module = module(shaped.table);
        bounds.push(quote! {
            (#table_module::namespace_id, (#table_module::id,)): ::diesel_builders::LoadFirst<C>
        });
    }
    for asset in &assets {
        let table_module = module(asset.table);
        bounds.push(quote! {
            ::diesel_builders::TableBuilder<#table_module::table>:
                ::diesel_builders::Insert<C, ValidationError: Into<::procedure_like::rows::TypedRowError>>
        });
    }
    Ok(quote! {
        /// The columns of `procedures` a typed procedure row is inserted with.
        #[derive(Debug, Clone, PartialEq, Eq)]
        pub struct ProcedureColumns {
            /// Key of the procedure.
            pub key: #procedure,
            /// Organization holding the procedure.
            pub organization: #organization,
            /// Project holding the procedure.
            pub project: #resource,
            /// User creating the procedure.
            pub created_by_id: ::rosetta_uuid::Uuid,
            /// Template the procedure executes.
            pub procedure_template: #procedure_template,
            /// Organization owning the template.
            pub procedure_template_organization: #organization,
            /// Status of the procedure.
            pub status_id: String,
            /// Procedure running the step this procedure executes.
            pub parent_procedure: Option<#procedure>,
            /// Template of the parent procedure.
            pub parent_template: Option<#procedure_template>,
            /// Step of the parent template this procedure executes.
            pub step: Option<#procedure_template_step>,
            /// Root of the procedure tree.
            pub root_procedure: #procedure,
            /// Procedure asset this procedure repeats the step for.
            pub repeat_procedure_asset: Option<#procedure_asset>,
            /// When the procedure is planned for.
            pub planned_for: Option<::rosetta_utc::TimestampUTC>,
            /// When the procedure started.
            pub started_at: Option<::rosetta_utc::TimestampUTC>,
            /// When the procedure ended.
            pub ended_at: Option<::rosetta_utc::TimestampUTC>,
            /// User performing the procedure.
            pub performed_by_id: Option<::rosetta_uuid::Uuid>,
            /// Note on the procedure.
            pub note: Option<String>,
        }

        /// The columns of `assets` a produced asset row is inserted with.
        #[derive(Debug, Clone, PartialEq, Eq)]
        pub struct AssetColumns {
            /// Key of the asset.
            pub key: #asset,
            /// Organization holding the asset.
            pub organization: #organization,
            /// Project holding the asset.
            pub project: #resource,
            /// User creating the asset.
            pub created_by_id: ::rosetta_uuid::Uuid,
            /// Model the asset instantiates.
            pub model: #asset_model,
            /// Organization owning the model.
            pub model_organization: #organization,
            /// Name of the asset, unique in its project.
            pub name: String,
            /// Description of the asset.
            pub description: Option<String>,
        }

        /// Writes and reads the rows of the typed procedure, template and asset
        /// tables a runner knows only by `table_name_id`.
        pub trait TypedRows {
            /// Inserts a procedure of the typed procedure table `table_name_id`
            /// with its `resources` and `procedures` rows.
            ///
            /// # Errors
            ///
            /// Returns an error if no typed procedure table has that name, a
            /// builder refuses a value or the connection refuses a row.
            fn insert_typed_procedure(
                &mut self,
                table_name_id: &str,
                columns: &ProcedureColumns,
            ) -> Result<(), ::procedure_like::rows::TypedRowError>;

            /// Sets or clears the measurements of procedure `key` of the typed
            /// procedure table `table_name_id`, keyed by
            /// `ColumnShape::name`. A procedure takes them while
            /// `in_progress`, before it is set `completed`.
            ///
            /// # Errors
            ///
            /// Returns an error if no typed procedure table has that name, it
            /// has no measurement of a given name, a value does not fit its
            /// column or the connection refuses the update.
            fn set_measurements(
                &mut self,
                table_name_id: &str,
                key: #procedure,
                values: &[(&str, Option<::procedure_like::rows::ColumnValue>)],
            ) -> Result<(), ::procedure_like::rows::TypedRowError>;

            /// The measurements of procedure `key` of the typed procedure table
            /// `table_name_id`, or the setpoints of template `key` of the typed
            /// template table `table_name_id`, keyed by `ColumnShape::name`.
            ///
            /// # Errors
            ///
            /// Returns an error if no typed procedure or template table has
            /// that name or the connection finds no row.
            fn typed_values(
                &mut self,
                table_name_id: &str,
                key: #resource,
            ) -> Result<Vec<(&'static str, Option<::procedure_like::rows::ColumnValue>)>, ::procedure_like::rows::TypedRowError>;

            /// Inserts an asset of the asset table `asset_table_name_id` with
            /// its ancestor rows, filling the required columns `columns` does
            /// not cover from `values`, keyed by `ColumnShape::name`.
            ///
            /// # Errors
            ///
            /// Returns an error if no asset table has that name, a required
            /// column has no value, a value names no required column or does
            /// not fit it, a builder refuses a value or the connection refuses
            /// a row.
            fn insert_produced_asset(
                &mut self,
                asset_table_name_id: &str,
                columns: &AssetColumns,
                values: &[(&str, ::procedure_like::rows::ColumnValue)],
            ) -> Result<(), ::procedure_like::rows::TypedRowError>;
        }

        impl<C> TypedRows for C
        where
            C: ::diesel::Connection,
            #(#bounds,)*
        {
            fn insert_typed_procedure(
                &mut self,
                table_name_id: &str,
                columns: &ProcedureColumns,
            ) -> Result<(), ::procedure_like::rows::TypedRowError> {
                use ::diesel_builders::prelude::*;
                match table_name_id {
                    #(#insert_procedure_arms,)*
                    other => Err(::procedure_like::rows::TypedRowError::UnknownTable(other.to_owned())),
                }
            }

            fn set_measurements(
                &mut self,
                table_name_id: &str,
                key: #procedure,
                values: &[(&str, Option<::procedure_like::rows::ColumnValue>)],
            ) -> Result<(), ::procedure_like::rows::TypedRowError> {
                use ::diesel::{BoolExpressionMethods, ExpressionMethods, QueryDsl};
                match table_name_id {
                    #(#set_measurements_arms,)*
                    other => Err(::procedure_like::rows::TypedRowError::UnknownTable(other.to_owned())),
                }
            }

            fn typed_values(
                &mut self,
                table_name_id: &str,
                key: #resource,
            ) -> Result<Vec<(&'static str, Option<::procedure_like::rows::ColumnValue>)>, ::procedure_like::rows::TypedRowError> {
                match table_name_id {
                    #(#typed_values_arms,)*
                    other => Err(::procedure_like::rows::TypedRowError::UnknownTable(other.to_owned())),
                }
            }

            fn insert_produced_asset(
                &mut self,
                asset_table_name_id: &str,
                columns: &AssetColumns,
                values: &[(&str, ::procedure_like::rows::ColumnValue)],
            ) -> Result<(), ::procedure_like::rows::TypedRowError> {
                use ::diesel_builders::prelude::*;
                match asset_table_name_id {
                    #(#insert_asset_arms,)*
                    other => Err(::procedure_like::rows::TypedRowError::UnknownTable(other.to_owned())),
                }
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use sql_traits::prelude::TargetName;
    use sqlparser::dialect::GenericDialect;

    use super::*;

    #[test]
    fn procedure_setters_write_resource_ownership() {
        let setters = procedure_setters("weighing_procedures").to_string();
        for setter in [
            quote! { .set_column::<crate::resources::parent_namespace_id>(Some(columns.project.namespace_id)) },
            quote! { .set_column::<crate::resources::parent_id>(Some(columns.project.id)) },
            quote! { .set_column::<crate::procedures::step_namespace_id>(columns.step.as_ref().map(|key| key.namespace_id)) },
            quote! { .set_column::<crate::resources::created_by_id>(Some(columns.created_by_id)) },
            quote! { .set_column::<crate::procedures::status_id>(columns.status_id.clone()) },
        ] {
            assert!(setters.contains(&setter.to_string()), "missing {setter}");
        }
        assert!(!setters.contains("parent_kind"));
        assert!(!setters.contains("ownables"));
    }

    #[test]
    fn procedure_copy_setters_copy_pairs_and_omit_server_written_status() {
        let database = ParserDB::parse(
            &GenericDialect {},
            "CREATE TABLE procedure_templates (namespace_id INT, id INT, organization_namespace_id INT, organization_id INT, PRIMARY KEY (namespace_id, id), UNIQUE (namespace_id, id, organization_namespace_id, organization_id));
             CREATE TABLE typed_templates (namespace_id INT, id INT, organization_namespace_id INT, organization_id INT, PRIMARY KEY (namespace_id, id), FOREIGN KEY (namespace_id, id) REFERENCES procedure_templates (namespace_id, id), UNIQUE (namespace_id, id, organization_namespace_id, organization_id));
             CREATE TABLE procedures (namespace_id INT, id INT, organization_namespace_id INT, organization_id INT, procedure_template_namespace_id INT, procedure_template_id INT, status_id TEXT, PRIMARY KEY (namespace_id, id), UNIQUE (namespace_id, id, procedure_template_namespace_id, procedure_template_id, status_id, organization_namespace_id, organization_id));
             CREATE TABLE typed (namespace_id INT, id INT, organization_namespace_id INT, organization_id INT, template_namespace_id INT, template_id INT, template_organization_namespace_id INT, template_organization_id INT, status_id TEXT, PRIMARY KEY (namespace_id, id), FOREIGN KEY (namespace_id, id) REFERENCES procedures (namespace_id, id), FOREIGN KEY (namespace_id, id, template_namespace_id, template_id, status_id, organization_namespace_id, organization_id) REFERENCES procedures (namespace_id, id, procedure_template_namespace_id, procedure_template_id, status_id, organization_namespace_id, organization_id), FOREIGN KEY (template_namespace_id, template_id, template_organization_namespace_id, template_organization_id) REFERENCES typed_templates (namespace_id, id, organization_namespace_id, organization_id));",
        ).unwrap();
        let table = database
            .table_by_target(TargetName::new("typed", false), IdentifierCase::AsWritten)
            .unwrap()
            .unwrap();
        let setters = procedure_copy_setters(table, &database).unwrap();
        let setters = quote! { #(#setters)* }.to_string();
        assert!(!setters.contains("status_id"));
        for setter in [
            quote! { .set_column::<crate::typed::template_namespace_id>(columns.procedure_template.namespace_id) },
            quote! { .set_column::<crate::typed::template_id>(columns.procedure_template.id) },
            quote! { .set_column::<crate::typed::organization_namespace_id>(columns.organization.namespace_id) },
            quote! { .set_column::<crate::typed::template_organization_namespace_id>(columns.procedure_template_organization.namespace_id) },
            quote! { .set_column::<crate::typed::template_organization_id>(columns.procedure_template_organization.id) },
        ] {
            assert!(setters.contains(&setter.to_string()), "missing {setter}");
        }
    }

    #[test]
    fn asset_setters_write_resource_ownership() {
        let database = ParserDB::parse(
            &GenericDialect {},
            "CREATE TABLE resources (namespace_id INT, id INT, organization_namespace_id INT, organization_id INT, parent_namespace_id INT, parent_id INT, parent_kind TEXT, created_by_id INT, PRIMARY KEY (namespace_id, id));
             CREATE TABLE asset_models (namespace_id INT, id INT, organization_namespace_id INT, organization_id INT, PRIMARY KEY (namespace_id, id), UNIQUE (namespace_id, id, organization_namespace_id, organization_id));
             CREATE TABLE assets (namespace_id INT, id INT, organization_namespace_id INT, organization_id INT, project_namespace_id INT, project_id INT, model_namespace_id INT, model_id INT, model_organization_namespace_id INT, model_organization_id INT, PRIMARY KEY (namespace_id, id), FOREIGN KEY (namespace_id, id) REFERENCES resources (namespace_id, id), FOREIGN KEY (model_namespace_id, model_id, model_organization_namespace_id, model_organization_id) REFERENCES asset_models (namespace_id, id, organization_namespace_id, organization_id), UNIQUE (namespace_id, id, model_namespace_id, model_id));
             CREATE TABLE container_models (namespace_id INT, id INT, organization_namespace_id INT, organization_id INT, PRIMARY KEY (namespace_id, id), FOREIGN KEY (namespace_id, id) REFERENCES asset_models (namespace_id, id), UNIQUE (namespace_id, id, organization_namespace_id, organization_id));
             CREATE TABLE source_models (namespace_id INT, id INT, organization_namespace_id INT, organization_id INT, PRIMARY KEY (namespace_id, id), FOREIGN KEY (namespace_id, id) REFERENCES asset_models (namespace_id, id), UNIQUE (namespace_id, id, organization_namespace_id, organization_id));
             CREATE TABLE containers (namespace_id INT, id INT, container_model_namespace_id INT, container_model_id INT, container_model_organization_namespace_id INT, container_model_organization_id INT, source_model_namespace_id INT, source_model_id INT, source_model_organization_namespace_id INT, source_model_organization_id INT, PRIMARY KEY (namespace_id, id), FOREIGN KEY (namespace_id, id) REFERENCES assets (namespace_id, id), FOREIGN KEY (namespace_id, id, container_model_namespace_id, container_model_id) REFERENCES assets (namespace_id, id, model_namespace_id, model_id), FOREIGN KEY (container_model_namespace_id, container_model_id, container_model_organization_namespace_id, container_model_organization_id) REFERENCES container_models (namespace_id, id, organization_namespace_id, organization_id), FOREIGN KEY (source_model_namespace_id, source_model_id, source_model_organization_namespace_id, source_model_organization_id) REFERENCES source_models (namespace_id, id, organization_namespace_id, organization_id));",
        ).unwrap();
        let table = database
            .table_by_target(TargetName::new("containers", false), IdentifierCase::AsWritten)
            .unwrap()
            .unwrap();
        let required = [
            "container_model_organization_namespace_id",
            "container_model_organization_id",
            "source_model_organization_namespace_id",
            "source_model_organization_id",
        ]
        .map(|name| (name.to_owned(), SqlType::Uuid));
        let asset = asset_table(table, &required, &database).unwrap();
        let values = asset.values.iter().map(|column| column.name.as_str()).collect::<Vec<_>>();
        assert_eq!(
            values,
            ["source_model_organization_namespace_id", "source_model_organization_id"]
        );
        let setters = asset.setters;
        let setters = quote! { #(#setters)* }.to_string();
        for setter in [
            quote! { .set_column::<crate::resources::namespace_id>(columns.key.namespace_id) },
            quote! { .set_column::<crate::resources::parent_namespace_id>(Some(columns.project.namespace_id)) },
            quote! { .set_column::<crate::resources::parent_id>(Some(columns.project.id)) },
            quote! { .set_column::<crate::resources::created_by_id>(Some(columns.created_by_id)) },
            quote! { .set_column::<crate::assets::model_namespace_id>(columns.model.namespace_id) },
            quote! { .set_column::<crate::assets::model_organization_namespace_id>(columns.model_organization.namespace_id) },
            quote! { .set_column::<crate::assets::model_organization_id>(columns.model_organization.id) },
            quote! { .set_column::<crate::containers::container_model_namespace_id>(columns.model.namespace_id) },
            quote! { .set_column::<crate::containers::container_model_id>(columns.model.id) },
            quote! { .set_column::<crate::containers::container_model_organization_namespace_id>(columns.model_organization.namespace_id) },
            quote! { .set_column::<crate::containers::container_model_organization_id>(columns.model_organization.id) },
        ] {
            assert!(setters.contains(&setter.to_string()), "missing {setter}");
        }
        assert!(!setters.contains("parent_kind"));
        assert!(!setters.contains("source_model_organization"));
    }
}
