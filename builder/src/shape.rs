//! Shapes of the typed APS tables, which the procedure runner renders
//! generically and the builder emits as `procedure_like` constants.

use pg_diesel::{
    PgDieselDatabase,
    model_metadata::{PgColumn, PgTable},
};
use proc_macro2::TokenStream;
use quote::{ToTokens, format_ident, quote};
use sql_procedure_rules::table_rules::{PROCEDURE_TEMPLATES_TABLE_NAME, PROCEDURES_TABLE_NAME};
use sql_traits::{
    errors::LookupError,
    prelude::{
        CheckConstraintLike, ColumnLike, DataTypeLike, DatabaseLike, ForeignKeyLike,
        IdentifierCase, TableLike, TargetName, TypeModifier,
    },
};
use sqlparser::ast::{BinaryOperator, Expr, Value};
use sqlparser_expr_eval::predicate::{literal, unwrapped};
use synql::prelude::EnumVariant;

/// A column of the parsed schema.
type Column = PgColumn;

/// Root of the asset tables.
const ASSETS_TABLE_NAME: &str = "assets";
/// Root of the asset model tables.
const ASSET_MODELS_TABLE_NAME: &str = "asset_models";
/// Table every slot triple references.
const SLOTS_TABLE_NAME: &str = "procedure_template_slots";
/// The modifier PostGIS stores for `geography(Point,4326)`.
const GEOGRAPHY_POINT_4326: i32 = (4326 << 8) | (1 << 2);

impl SqlType {
    /// The type of `column`.
    ///
    /// # Panics
    ///
    /// Panics if the type has no variant.
    fn of(column: &Column, database: &PgDieselDatabase) -> Self {
        let data_type = column.data_type(database);
        let name = data_type.normalized_name(database);
        Self::named(&name, data_type.typmod(database))
            .unwrap_or_else(|| panic!("`{}` has the unshaped type `{name}`", column.column_name()))
    }

    /// The variant of the type normalized as `name` under `typmod`, if any.
    /// The catalog names `geography(Point,4326)` bare and keeps the point
    /// shape and SRID in `typmod`.
    fn named(name: &str, typmod: Option<TypeModifier>) -> Option<Self> {
        match (name, typmod) {
            ("DOUBLE PRECISION", _) => Some(Self::DoublePrecision),
            ("SMALLINT", _) => Some(Self::SmallInt),
            ("UUID", _) => Some(Self::Uuid),
            ("TIMESTAMPTZ" | "TIMESTAMP WITH TIME ZONE", _) => Some(Self::Timestamptz),
            ("BYTEA", _) => Some(Self::Bytea),
            ("GEOGRAPHY", Some(TypeModifier::Modified(GEOGRAPHY_POINT_4326))) => {
                Some(Self::GeographyPoint)
            }
            _ => None,
        }
    }
}

impl Unit {
    /// The unit the suffix of `column_name` names.
    fn of(column_name: &str) -> Option<Self> {
        [
            ("_kg", Self::Kilogram),
            ("_l", Self::Liter),
            ("_k", Self::Kelvin),
            ("_s", Self::Second),
            ("_pa", Self::Pascal),
            ("_hz", Self::Hertz),
            ("_rpm", Self::RevolutionsPerMinute),
            ("_percentage", Self::Percentage),
            ("_m", Self::Meter),
            ("_count", Self::Count),
        ]
        .into_iter()
        .find_map(|(suffix, unit)| column_name.ends_with(suffix).then_some(unit))
    }
}

impl SlotRole {
    /// The role a slot triple's generated role column holds, given as a
    /// literal or, beside an optional slot, as the one result of a `CASE`
    /// answering `NULL` otherwise.
    ///
    /// # Panics
    ///
    /// Panics if the column does not generate a known role literal.
    fn of(column: &Column) -> Self {
        let generated = column.generation_expression().map(|generated| {
            match unwrapped(generated) {
                Expr::Case { operand: None, conditions, else_result, .. }
                    if else_result
                        .as_deref()
                        .is_none_or(|other| matches!(literal(other), Some(Value::Null))) =>
                {
                    match conditions.as_slice() {
                        [only] => &only.result,
                        _ => generated,
                    }
                }
                _ => generated,
            }
        });
        let role = match generated.and_then(literal) {
            Some(Value::SingleQuotedString(role)) => role.as_str(),
            _ => "",
        };
        match role {
            "input" => Self::Input,
            "consumed" => Self::Consumed,
            "produced" => Self::Produced,
            "intermediate" => Self::Intermediate,
            "instrument" => Self::Instrument,
            _ => panic!("`{}` generates no slot role", column.column_name()),
        }
    }
}

impl ColumnShape {
    /// The shape of `column`, required as given.
    ///
    /// # Panics
    ///
    /// Panics if the column has an unshaped type.
    fn of(
        column: &Column,
        required: bool,
        database: &PgDieselDatabase,
    ) -> Result<Self, LookupError> {
        let name = column.column_name();
        Ok(Self {
            name: name.to_owned(),
            label: column.column_doc(database)?.map(str::to_owned),
            sql_type: SqlType::of(column, database),
            unit: Unit::of(name),
            required,
        })
    }
}

/// The `procedure_like::shape` path of the variant sharing `value`'s name.
fn variant(enumeration: &str, value: impl std::fmt::Debug) -> TokenStream {
    let enumeration = format_ident!("{enumeration}");
    let variant = format_ident!("{value:?}");
    quote! { procedure_like::shape::#enumeration::#variant }
}

impl ToTokens for ColumnShape {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        let Self { name, label, sql_type, unit, required } = self;
        let sql_type = variant("SqlType", sql_type);
        let label = match label {
            Some(label) => quote! { Some(#label) },
            None => quote! { None },
        };
        let unit = match unit {
            Some(unit) => {
                let unit = variant("Unit", unit);
                quote! { Some(#unit) }
            }
            None => quote! { None },
        };
        tokens.extend(quote! {
            procedure_like::shape::ColumnShape {
                name: #name,
                label: #label,
                sql_type: #sql_type,
                unit: #unit,
                required: #required,
            }
        });
    }
}

impl ToTokens for ProcedureShape {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        let Self { table_name, template_table_name, measurements } = self;
        tokens.extend(quote! {
            procedure_like::shape::ProcedureShape {
                table_name: #table_name,
                template_table_name: #template_table_name,
                measurements: &[#(#measurements),*],
            }
        });
    }
}

impl ToTokens for SlotShape {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        let Self {
            name,
            role,
            model_table_name,
            slot_column,
            model_column,
            placed_into,
            retrieved_from,
        } = self;
        let role = variant("SlotRole", role);
        let placed_into = match placed_into {
            Some(holder) => quote! { Some(#holder) },
            None => quote! { None },
        };
        let retrieved_from = match retrieved_from {
            Some(holder) => quote! { Some(#holder) },
            None => quote! { None },
        };
        tokens.extend(quote! {
            procedure_like::shape::SlotShape {
                name: #name,
                role: #role,
                model_table_name: #model_table_name,
                slot_column: #slot_column,
                model_column: #model_column,
                placed_into: #placed_into,
                retrieved_from: #retrieved_from,
            }
        });
    }
}

impl ToTokens for TemplateShape {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        let Self { table_name, setpoints, slots } = self;
        tokens.extend(quote! {
            procedure_like::shape::TemplateShape {
                table_name: #table_name,
                setpoints: &[#(#setpoints),*],
                slots: &[#(#slots),*],
            }
        });
    }
}

impl ToTokens for AssetModelShape {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        let Self { table_name, asset_table_name, model_column, required } = self;
        tokens.extend(quote! {
            procedure_like::shape::AssetModelShape {
                table_name: #table_name,
                asset_table_name: #asset_table_name,
                model_column: #model_column,
                required: &[#(#required),*],
            }
        });
    }
}

/// The `<TABLE>_SHAPE` const of `table`, if it is a typed procedure, a typed
/// template or an asset model with an asset table. The table name keeps the
/// consts of tables sharing a crate apart.
///
/// # Errors
///
/// Returns an error if a table or column cannot be looked up in `database`.
pub fn shape_const(
    table: &PgTable,
    database: &PgDieselDatabase,
) -> Result<Option<TokenStream>, LookupError> {
    let (shape_type, shape) = if let Some(shape) = procedure_shape(table, database)? {
        (format_ident!("ProcedureShape"), shape.into_token_stream())
    } else if let Some(shape) = template_shape(table, database)? {
        (format_ident!("TemplateShape"), shape.into_token_stream())
    } else if let Some(shape) = asset_model_shape(table, database)? {
        (format_ident!("AssetModelShape"), shape.into_token_stream())
    } else {
        return Ok(None);
    };
    let documentation = format!("Shape of `{}` the procedure runner renders.", table.table_name());
    let const_ident = shape_const_ident(table);
    Ok(Some(quote! {
        #[doc = #documentation]
        pub const #const_ident: procedure_like::shape::#shape_type = #shape;
    }))
}

/// The name of the shape const of `table`.
fn shape_const_ident(table: &PgTable) -> proc_macro2::Ident {
    format_ident!("{}_SHAPE", table.table_name().to_uppercase())
}

/// The functions finding a shape by `table_name_id`, one for each kind of
/// shape, over `tables` each paired with the path of the crate holding it.
///
/// # Errors
///
/// Returns an error if a table or column cannot be looked up in `database`.
pub fn shape_lookups(
    tables: &[(&PgTable, TokenStream)],
    database: &PgDieselDatabase,
) -> Result<TokenStream, LookupError> {
    let mut procedures = Vec::new();
    let mut templates = Vec::new();
    let mut asset_models = Vec::new();
    for (table, crate_path) in tables {
        let name = table.table_name();
        let const_ident = shape_const_ident(table);
        let variants = EnumVariant::from_labels([name]);
        let category = variants[0].ident();
        let arm = quote! { crate::TableKind::#category => Some(&#crate_path::#const_ident) };
        if procedure_shape(table, database)?.is_some() {
            procedures.push(arm);
        } else if template_shape(table, database)?.is_some() {
            templates.push(arm);
        } else if asset_model_shape(table, database)?.is_some() {
            asset_models.push(arm);
        }
    }
    Ok(quote! {
        /// The shape of the typed procedure table named `table_name_id`.
        #[must_use]
        pub fn procedure_shape(
            table_name_id: &str,
        ) -> Option<&'static procedure_like::shape::ProcedureShape> {
            match aps_traits::table_kind_from_label(table_name_id)? {
                #(#procedures,)*
                _ => None,
            }
        }

        /// The shape of the typed template table named `table_name_id`.
        #[must_use]
        pub fn template_shape(
            table_name_id: &str,
        ) -> Option<&'static procedure_like::shape::TemplateShape> {
            match aps_traits::table_kind_from_label(table_name_id)? {
                #(#templates,)*
                _ => None,
            }
        }

        /// The shape of the asset model table named `table_name_id`.
        #[must_use]
        pub fn asset_model_shape(
            table_name_id: &str,
        ) -> Option<&'static procedure_like::shape::AssetModelShape> {
            match aps_traits::table_kind_from_label(table_name_id)? {
                #(#asset_models,)*
                _ => None,
            }
        }
    })
}

/// The table named `name`.
///
/// # Panics
///
/// Panics if the schema has no table of that name.
pub(crate) fn named<'db>(
    database: &'db PgDieselDatabase,
    name: &str,
) -> Result<&'db PgTable, LookupError> {
    Ok(database
        .table_by_target(TargetName::new(name, false), IdentifierCase::AsWritten)?
        .unwrap_or_else(|| panic!("the schema declares no `{name}`")))
}

/// Whether `table` extends the table named `root` without being it.
fn is_subtype_of(
    table: &PgTable,
    root: &str,
    database: &PgDieselDatabase,
) -> Result<bool, LookupError> {
    let root = named(database, root)?;
    Ok(table != root && table.is_descendant_of(database, root)?)
}

/// The columns of `table` its user fills, which take part in no key and are
/// not generated. A column is required when it is `NOT NULL` or when the
/// `completed` status requires it.
fn user_columns(
    table: &PgTable,
    database: &PgDieselDatabase,
) -> Result<Vec<ColumnShape>, LookupError> {
    let completion_columns = table
        .check_constraints(database)?
        .filter_map(|check| {
            completion_requirement(CheckConstraintLike::expression(check, database))
        })
        .collect::<Vec<_>>();
    let mut shapes = Vec::new();
    for column in table.columns(database)? {
        if column.is_primary_key(database)?
            || column.is_part_of_foreign_key(database)?
            || column.generation_expression().is_some()
        {
            continue;
        }
        let required =
            !column.is_nullable(database)? || completion_columns.contains(&column.column_name());
        shapes.push(ColumnShape::of(column, required, database)?);
    }
    Ok(shapes)
}

/// The column `check` requires once the row is `completed`, when it is
/// `status_id <> 'completed' OR column IS NOT NULL` read through parentheses
/// and casts.
fn completion_requirement(check: &Expr) -> Option<&str> {
    let Expr::BinaryOp { left, op: BinaryOperator::Or, right } = unwrapped(check) else {
        return None;
    };
    let Expr::BinaryOp { left: status, op: BinaryOperator::NotEq, right: completed } =
        unwrapped(left)
    else {
        return None;
    };
    let Expr::IsNotNull { expr: required, .. } = unwrapped(right) else {
        return None;
    };
    match (unwrapped(status), literal(completed), unwrapped(required)) {
        (
            Expr::Identifier(status),
            Some(Value::SingleQuotedString(completed)),
            Expr::Identifier(required),
        ) if status.value == "status_id" && completed == "completed" => {
            Some(required.value.as_str())
        }
        _ => None,
    }
}

/// SQL type of a shaped column.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SqlType {
    /// `DOUBLE PRECISION`.
    DoublePrecision,
    /// `SMALLINT`.
    SmallInt,
    /// `GEOGRAPHY(POINT, 4326)`.
    GeographyPoint,
    /// `UUID`.
    Uuid,
    /// `TIMESTAMPTZ`.
    Timestamptz,
    /// `BYTEA`.
    Bytea,
}

/// Unit of a shaped column, read from the suffix of its name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unit {
    /// `_kg`.
    Kilogram,
    /// `_l`.
    Liter,
    /// `_k`.
    Kelvin,
    /// `_s`.
    Second,
    /// `_pa`.
    Pascal,
    /// `_hz`.
    Hertz,
    /// `_rpm`.
    RevolutionsPerMinute,
    /// `_percentage`.
    Percentage,
    /// `_count`.
    Count,
    /// `_m`.
    Meter,
}

/// Role a template slot requires of its asset.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SlotRole {
    /// `input`.
    Input,
    /// `consumed`.
    Consumed,
    /// `produced`.
    Produced,
    /// `intermediate`.
    Intermediate,
    /// `instrument`.
    Instrument,
}

/// A column the runner shows and the user fills.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ColumnShape {
    /// Column name.
    pub name: String,
    /// Column comment, if the column has one.
    pub label: Option<String>,
    /// SQL type of the column.
    pub sql_type: SqlType,
    /// Unit of the column, if its name carries one.
    pub unit: Option<Unit>,
    /// Whether the row needs a value once complete, at insert for a template
    /// or an asset and at completion for a procedure.
    pub required: bool,
}

/// Measurements of a typed procedure table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcedureShape {
    /// Typed procedure table.
    pub table_name: String,
    /// Typed template table the procedure executes.
    pub template_table_name: String,
    /// Columns recording what the procedure measured.
    pub measurements: Vec<ColumnShape>,
}

/// A slot a typed template declares through its slot triple.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SlotShape {
    /// Slot name, the prefix of its triple.
    pub name: String,
    /// Role the slot requires.
    pub role: SlotRole,
    /// Model table the slot's asset model belongs to.
    pub model_table_name: String,
    /// Column holding the slot.
    pub slot_column: String,
    /// Column holding the admissible asset model.
    pub model_column: String,
    /// Slot whose assets hold this slot's assets once the procedure completes.
    pub placed_into: Option<String>,
    /// Slot whose assets held this slot's assets until the procedure took them
    /// out.
    pub retrieved_from: Option<String>,
}

/// Setpoints and slots of a typed template table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TemplateShape {
    /// Typed template table.
    pub table_name: String,
    /// Columns fixing how the procedure runs.
    pub setpoints: Vec<ColumnShape>,
    /// Slots the template declares.
    pub slots: Vec<SlotShape>,
}

/// The asset table rows of an asset model are created in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssetModelShape {
    /// Asset model table.
    pub table_name: String,
    /// Asset table a `produced` slot of this model creates rows in.
    pub asset_table_name: String,
    /// Column of the asset table naming its model.
    pub model_column: String,
    /// Columns of the asset table an insert must fill.
    pub required: Vec<ColumnShape>,
}

/// The shape of `table` if it is a typed procedure table.
///
/// # Errors
///
/// Returns an error if a table or column cannot be looked up in `database`.
pub fn procedure_shape(
    table: &PgTable,
    database: &PgDieselDatabase,
) -> Result<Option<ProcedureShape>, LookupError> {
    if !is_subtype_of(table, PROCEDURES_TABLE_NAME, database)? {
        return Ok(None);
    }
    let mut template_tables = Vec::new();
    for foreign_key in table.foreign_keys(database)? {
        let referenced = foreign_key.referenced_table(database)?;
        if is_subtype_of(referenced, PROCEDURE_TEMPLATES_TABLE_NAME, database)?
            && !template_tables.iter().any(|name| name == referenced.table_name())
        {
            template_tables.push(referenced.table_name().to_owned());
        }
    }
    let [template_table_name] = <[String; 1]>::try_from(template_tables).unwrap_or_else(|tables| {
        panic!("`{}` references the typed templates {tables:?}", table.table_name())
    });
    Ok(Some(ProcedureShape {
        table_name: table.table_name().to_owned(),
        template_table_name,
        measurements: user_columns(table, database)?,
    }))
}

/// The shape of `table` if it is a typed template table.
///
/// # Errors
///
/// Returns an error if a table or column cannot be looked up in `database`.
pub fn template_shape(
    table: &PgTable,
    database: &PgDieselDatabase,
) -> Result<Option<TemplateShape>, LookupError> {
    if !is_subtype_of(table, PROCEDURE_TEMPLATES_TABLE_NAME, database)? {
        return Ok(None);
    }
    let mut slots = Vec::new();
    let mut links = Vec::new();
    for foreign_key in table.foreign_keys(database)? {
        if foreign_key.referenced_table(database)?.table_name() != SLOTS_TABLE_NAME {
            continue;
        }
        let key = foreign_key
            .host_columns(database)?
            .filter(|column| !is_namespace(column.column_name()))
            .collect::<Vec<_>>();
        match key.as_slice() {
            [slot_column, _, model_column, role_column, _] => {
                let mut model_table_name = None;
                for model_key in model_column.foreign_keys(database)? {
                    let referenced = model_key.referenced_table(database)?;
                    if referenced.table_name() != SLOTS_TABLE_NAME
                        && model_key
                            .referenced_column_for_host_column(database, model_column)?
                            .is_some_and(|column| column.column_name() == "id")
                    {
                        let candidate_name = referenced.table_name();
                        if let Some(existing_name) = model_table_name {
                            assert_eq!(
                                existing_name,
                                candidate_name,
                                "`{}` references different model tables",
                                model_column.column_name()
                            );
                        }
                        model_table_name = Some(candidate_name);
                    }
                }
                let model_table_name = model_table_name
                    .unwrap_or_else(|| {
                        panic!("`{}` references no model table", model_column.column_name())
                    })
                    .to_owned();
                slots.push(SlotShape {
                    name: slot_name(slot_column).to_owned(),
                    role: SlotRole::of(role_column),
                    model_table_name,
                    slot_column: slot_column.column_name().to_owned(),
                    model_column: model_column.column_name().to_owned(),
                    placed_into: None,
                    retrieved_from: None,
                });
            }
            [held_column, _, holder_column, _] => {
                let link = foreign_key
                    .referenced_column_for_host_column(database, holder_column)?
                    .unwrap_or_else(|| {
                        panic!("`{}` maps onto no slot column", holder_column.column_name())
                    })
                    .column_name()
                    .to_owned();
                links.push((
                    slot_name(held_column).to_owned(),
                    slot_name(holder_column).to_owned(),
                    link,
                ));
            }
            _ => panic!("a slot key of `{}` spans {} columns", table.table_name(), key.len()),
        }
    }
    for (held, holder, link) in links {
        let slot = slots.iter_mut().find(|slot| slot.name == held).unwrap_or_else(|| {
            panic!("`{}` links the undeclared slot `{held}`", table.table_name())
        });
        match link.as_str() {
            "placed_into_slot_id" => slot.placed_into = Some(holder),
            "retrieved_from_slot_id" => slot.retrieved_from = Some(holder),
            other => {
                panic!(
                    "`{}` links `{held}` through the unknown slot column `{other}`",
                    table.table_name()
                )
            }
        }
    }
    Ok(Some(TemplateShape {
        table_name: table.table_name().to_owned(),
        setpoints: user_columns(table, database)?,
        slots,
    }))
}

/// Whether `column_name` names the namespace half of an identity pair.
fn is_namespace(column_name: &str) -> bool {
    column_name == "namespace_id" || column_name.ends_with("_namespace_id")
}

/// The slot name `column` prefixes to `_slot_id`.
///
/// # Panics
///
/// Panics if `column` does not end in `_slot_id`.
fn slot_name(column: &Column) -> &str {
    column
        .column_name()
        .strip_suffix("_slot_id")
        .unwrap_or_else(|| panic!("`{}` does not end in `_slot_id`", column.column_name()))
}

/// The shape of `table` if it is an asset model table with an asset table.
///
/// The asset table is the most concrete one whose model column references
/// `table` or a table `table` extends, since such a key admits a model of
/// every table extending the referenced one. The catalog's
/// `instance_table_name` applies the same rule.
///
/// # Errors
///
/// Returns an error if a table or column cannot be looked up in `database`.
///
/// # Panics
///
/// Panics if no candidate asset table extends every other candidate, which a
/// schema whose asset tables follow its model tables never produces.
pub fn asset_model_shape(
    table: &PgTable,
    database: &PgDieselDatabase,
) -> Result<Option<AssetModelShape>, LookupError> {
    if !is_subtype_of(table, ASSET_MODELS_TABLE_NAME, database)? {
        return Ok(None);
    }
    let mut candidates = Vec::new();
    for asset_table in database.tables() {
        if !is_subtype_of(asset_table, ASSETS_TABLE_NAME, database)? {
            continue;
        }
        if let Some(model_column) = model_column_naming(asset_table, table, database)? {
            candidates.push((asset_table, model_column));
        }
    }
    if candidates.is_empty() {
        return Ok(None);
    }
    let mut most_concrete = None;
    'candidates: for (index, (asset_table, _)) in candidates.iter().enumerate() {
        for (other, _) in &candidates {
            if other != asset_table && !asset_table.is_descendant_of(database, other)? {
                continue 'candidates;
            }
        }
        most_concrete = Some(index);
        break;
    }
    let index = most_concrete.unwrap_or_else(|| {
        panic!("no asset table of `{}` extends every other", table.table_name())
    });
    let (asset_table, model_column) = candidates.swap_remove(index);
    let mut required = Vec::new();
    for column in asset_table.columns(database)? {
        if column.is_primary_key(database)?
            || column.is_nullable(database)?
            || column.has_default()
            || column.generation_expression().is_some()
        {
            continue;
        }
        required.push(ColumnShape::of(column, true, database)?);
    }
    Ok(Some(AssetModelShape {
        table_name: table.table_name().to_owned(),
        asset_table_name: asset_table.table_name().to_owned(),
        model_column,
        required,
    }))
}

/// The column of `asset_table` naming its model when that model may belong
/// to `model_table`, the column the asset's key pairs with in the key to
/// `assets (id, model_id)`, or to `assets (id, model_id, organization_id)`
/// with the row's own `organization_id`, each identifier beside its
/// namespace, and that a key to the `id` of `model_table` or a table it
/// extends covers.
fn model_column_naming(
    asset_table: &PgTable,
    model_table: &PgTable,
    database: &PgDieselDatabase,
) -> Result<Option<String>, LookupError> {
    for asset_key in asset_table.foreign_keys(database)? {
        if asset_key.referenced_table(database)?.table_name() != ASSETS_TABLE_NAME {
            continue;
        }
        let referenced = asset_key
            .referenced_columns(database)?
            .map(ColumnLike::column_name)
            .filter(|column_name| !is_namespace(column_name))
            .collect::<Vec<_>>();
        let host = asset_key
            .host_columns(database)?
            .filter(|column| !is_namespace(column.column_name()))
            .collect::<Vec<_>>();
        let (asset_column, model_column) = match (host.as_slice(), referenced.as_slice()) {
            ([asset_column, model_column], ["id", "model_id"]) => (asset_column, model_column),
            (
                [asset_column, model_column, organization_column],
                ["id", "model_id", "organization_id"],
            ) if organization_column.column_name() == "organization_id" => {
                (asset_column, model_column)
            }
            _ => continue,
        };
        if !asset_column.is_primary_key(database)? {
            continue;
        }
        for model_key in model_column.foreign_keys(database)? {
            let referenced_table = model_key.referenced_table(database)?;
            if (referenced_table == model_table
                || model_table.is_descendant_of(database, referenced_table)?)
                && model_key
                    .referenced_column_for_host_column(database, model_column)?
                    .is_some_and(|column| column.column_name() == "id")
            {
                return Ok(Some(model_column.column_name().to_owned()));
            }
        }
    }
    Ok(None)
}

#[cfg(test)]
mod tests {
    use std::{path::Path, sync::LazyLock};

    use sql_traits::prelude::{DatabaseLike, IdentifierCase, TargetName};

    use super::*;
    use crate::gate::Schema;

    static SCHEMA: LazyLock<Schema> =
        LazyLock::new(|| Schema::load(Path::new(".."), false).expect("the schema loads"));

    fn table(name: &str) -> &'static PgTable {
        SCHEMA
            .database
            .table_by_target(TargetName::new(name, false), IdentifierCase::AsWritten)
            .expect("the table lookup succeeds")
            .unwrap_or_else(|| panic!("the schema declares `{name}`"))
    }

    fn column(
        name: &str,
        label: &str,
        sql_type: SqlType,
        unit: Option<Unit>,
        required: bool,
    ) -> ColumnShape {
        ColumnShape {
            name: name.to_owned(),
            label: Some(label.to_owned()),
            sql_type,
            unit,
            required,
        }
    }

    fn slot(name: &str, role: SlotRole, model_table_name: &str) -> SlotShape {
        SlotShape {
            name: name.to_owned(),
            role,
            model_table_name: model_table_name.to_owned(),
            slot_column: format!("{name}_slot_id"),
            model_column: format!("{name}_model_id"),
            placed_into: None,
            retrieved_from: None,
        }
    }

    #[test]
    fn a_measurement_the_completed_status_requires_is_required() {
        let shape = procedure_shape(table("weighing_procedures"), &SCHEMA.database).unwrap();
        assert_eq!(
            shape,
            Some(ProcedureShape {
                table_name: "weighing_procedures".to_owned(),
                template_table_name: "weighing_procedure_templates".to_owned(),
                measurements: vec![column(
                    "mass_kg",
                    "Mass in kilograms.",
                    SqlType::DoublePrecision,
                    Some(Unit::Kilogram),
                    true,
                )],
            })
        );
    }

    #[test]
    fn a_measurement_without_a_unit_suffix_has_no_unit() {
        let shape = procedure_shape(table("geopositioning_procedures"), &SCHEMA.database)
            .unwrap()
            .expect("geopositioning is a typed procedure");
        let measurements = shape
            .measurements
            .iter()
            .map(|column| (column.name.as_str(), column.sql_type, column.unit, column.required))
            .collect::<Vec<_>>();
        assert_eq!(
            measurements,
            [
                ("location", SqlType::GeographyPoint, None, true),
                ("horizontal_accuracy_m", SqlType::DoublePrecision, Some(Unit::Meter), false),
                ("altitude_m", SqlType::DoublePrecision, Some(Unit::Meter), false),
                ("vertical_accuracy_m", SqlType::DoublePrecision, Some(Unit::Meter), false),
                ("fixed_at", SqlType::Timestamptz, None, false),
            ]
        );
    }

    #[test]
    fn a_typed_procedure_without_measurements_has_an_empty_shape() {
        let shape = procedure_shape(table("disposal_procedures"), &SCHEMA.database)
            .unwrap()
            .expect("disposal is a typed procedure");
        assert_eq!(shape.template_table_name, "disposal_procedure_templates");
        assert!(shape.measurements.is_empty());
    }

    #[test]
    fn untyped_tables_have_no_procedure_or_template_shape() {
        for name in ["procedures", "procedure_templates", "assets", "samples"] {
            assert_eq!(procedure_shape(table(name), &SCHEMA.database).unwrap(), None, "{name}");
            assert_eq!(template_shape(table(name), &SCHEMA.database).unwrap(), None, "{name}");
        }
    }

    #[test]
    fn a_template_shape_holds_its_setpoints_and_slot_triples() {
        let shape = template_shape(table("ball_mill_procedure_templates"), &SCHEMA.database);
        assert_eq!(
            shape.unwrap(),
            Some(TemplateShape {
                table_name: "ball_mill_procedure_templates".to_owned(),
                setpoints: vec![
                    column(
                        "temperature_k",
                        "Target temperature in kelvin.",
                        SqlType::DoublePrecision,
                        Some(Unit::Kelvin),
                        true,
                    ),
                    column(
                        "temperature_tolerance_percentage",
                        "Allowed temperature deviation as a percentage of the target.",
                        SqlType::DoublePrecision,
                        Some(Unit::Percentage),
                        true,
                    ),
                    column(
                        "duration_s",
                        "Treatment duration in seconds.",
                        SqlType::DoublePrecision,
                        Some(Unit::Second),
                        true,
                    ),
                    column(
                        "duration_tolerance_percentage",
                        "Allowed duration deviation as a percentage of the target.",
                        SqlType::DoublePrecision,
                        Some(Unit::Percentage),
                        true,
                    ),
                    column(
                        "frequency_hz",
                        "Oscillation frequency in hertz.",
                        SqlType::DoublePrecision,
                        Some(Unit::Hertz),
                        true,
                    ),
                    column(
                        "frequency_hz_tolerance_percentage",
                        "Allowed frequency deviation as a percentage of the target.",
                        SqlType::DoublePrecision,
                        Some(Unit::Percentage),
                        true,
                    ),
                    column(
                        "bead_count",
                        "Number of grinding beads.",
                        SqlType::SmallInt,
                        Some(Unit::Count),
                        true,
                    ),
                ],
                slots: vec![
                    slot("bead", SlotRole::Instrument, "bead_models"),
                    slot("milled_with", SlotRole::Instrument, "ball_mill_machine_models"),
                    slot("milled_container", SlotRole::Input, "volumetric_container_models"),
                ],
            })
        );
    }

    #[test]
    fn a_slot_model_under_a_composite_key_names_the_model_table() {
        let shape = template_shape(table("harvesting_procedure_templates"), &SCHEMA.database)
            .unwrap()
            .expect("harvesting is a typed template");
        assert_eq!(
            shape.slots,
            vec![
                slot("sample_source", SlotRole::Input, "sample_source_models"),
                slot("sample", SlotRole::Produced, "sample_models"),
            ]
        );
    }

    #[test]
    fn an_optional_slot_keeps_the_role_its_column_generates_beside_it() {
        let shape = template_shape(table("geopositioning_procedure_templates"), &SCHEMA.database)
            .unwrap()
            .expect("geopositioning is a typed template");
        assert_eq!(
            shape.slots,
            vec![
                slot("geopositioned_with", SlotRole::Instrument, "geopositioning_device_models"),
                slot("geopositioned_asset", SlotRole::Input, "physical_asset_models"),
            ]
        );
    }

    #[test]
    fn a_slot_link_names_the_slot_holding_its_assets() {
        let storage = template_shape(table("storage_procedure_templates"), &SCHEMA.database)
            .unwrap()
            .expect("storage is a typed template");
        let stored_asset = storage
            .slots
            .iter()
            .find(|slot| slot.name == "stored_asset")
            .expect("storage declares `stored_asset`");
        assert_eq!(stored_asset.placed_into.as_deref(), Some("stored_into"));
        assert_eq!(stored_asset.retrieved_from, None);
        let retrieval = template_shape(table("retrieval_procedure_templates"), &SCHEMA.database)
            .unwrap()
            .expect("retrieval is a typed template");
        let retrieved_asset = retrieval
            .slots
            .iter()
            .find(|slot| slot.name == "retrieved_asset")
            .expect("retrieval declares `retrieved_asset`");
        assert_eq!(retrieved_asset.retrieved_from.as_deref(), Some("retrieved_from"));
        assert_eq!(retrieved_asset.placed_into, None);
    }

    #[test]
    fn an_asset_model_names_the_asset_table_and_its_required_columns() {
        let shape = asset_model_shape(table("sample_models"), &SCHEMA.database).unwrap();
        assert_eq!(
            shape,
            Some(AssetModelShape {
                table_name: "sample_models".to_owned(),
                asset_table_name: "samples".to_owned(),
                model_column: "sample_model_id".to_owned(),
                required: vec![
                    column(
                        "organization_namespace_id",
                        "Namespace of `organization_id`.",
                        SqlType::Uuid,
                        None,
                        true,
                    ),
                    column(
                        "organization_id",
                        "Organization containing this resource.",
                        SqlType::Uuid,
                        None,
                        true,
                    ),
                    column(
                        "sample_model_namespace_id",
                        "Namespace of `sample_model_id`.",
                        SqlType::Uuid,
                        None,
                        true,
                    ),
                    column(
                        "sample_model_id",
                        "Sample model instantiated by this physical sample.",
                        SqlType::Uuid,
                        None,
                        true,
                    ),
                    column(
                        "sample_model_organization_namespace_id",
                        "Namespace of `sample_model_organization_id`.",
                        SqlType::Uuid,
                        None,
                        true,
                    ),
                    column(
                        "sample_model_organization_id",
                        "connetto organization owning the row named by `sample_model_id`.",
                        SqlType::Uuid,
                        None,
                        true,
                    ),
                    column(
                        "sample_source_model_namespace_id",
                        "Namespace of `sample_source_model_id`.",
                        SqlType::Uuid,
                        None,
                        true,
                    ),
                    column(
                        "sample_source_model_id",
                        "Required source-model family of the sample model.",
                        SqlType::Uuid,
                        None,
                        true,
                    ),
                    column(
                        "sample_source_model_organization_namespace_id",
                        "Namespace of `sample_source_model_organization_id`.",
                        SqlType::Uuid,
                        None,
                        true,
                    ),
                    column(
                        "sample_source_model_organization_id",
                        "connetto organization owning the row named by `sample_source_model_id`.",
                        SqlType::Uuid,
                        None,
                        true,
                    ),
                ],
            })
        );
    }

    #[test]
    fn an_asset_model_referenced_by_a_single_column_key_is_found() {
        let shape = asset_model_shape(table("physical_asset_models"), &SCHEMA.database)
            .unwrap()
            .expect("physical asset models have physical assets");
        assert_eq!(shape.asset_table_name, "physical_assets");
        assert_eq!(shape.model_column, "physical_asset_model_id");
    }

    #[test]
    fn a_model_extending_a_model_table_instantiates_its_most_concrete_asset_table() {
        let shape =
            asset_model_shape(table("weighed_volumetric_container_models"), &SCHEMA.database)
                .unwrap()
                .expect("weighed volumetric containers are volumetric containers");
        assert_eq!(shape.asset_table_name, "volumetric_containers");
        assert_eq!(shape.model_column, "volumetric_container_model_id");
    }

    #[test]
    fn a_phone_lot_instantiates_phone_devices() {
        let shape = asset_model_shape(table("commercial_phone_device_lots"), &SCHEMA.database)
            .unwrap()
            .expect("phone lots have phone devices");
        assert_eq!(shape.asset_table_name, "phone_devices");
        assert_eq!(shape.model_column, "commercial_phone_device_lot_id");
    }

    #[test]
    fn a_device_model_no_device_table_admits_instantiates_a_physical_asset() {
        let shape = asset_model_shape(table("centrifuge_models"), &SCHEMA.database)
            .unwrap()
            .expect("centrifuge models have physical assets");
        assert_eq!(shape.asset_table_name, "physical_assets");
        assert_eq!(shape.model_column, "physical_asset_model_id");
    }

    #[test]
    fn each_shape_const_carries_its_table_name_so_grouped_crates_hold_several() {
        let names =
            ["weighing_procedures", "weighing_procedure_templates", "sample_models"].map(|name| {
                let tokens = shape_const(table(name), &SCHEMA.database).unwrap().unwrap();
                let text = tokens.to_string();
                let after_const = text.split("pub const ").nth(1).expect("a const item");
                after_const.split_whitespace().next().unwrap().trim_end_matches(':').to_owned()
            });
        assert_eq!(
            names,
            [
                "WEIGHING_PROCEDURES_SHAPE",
                "WEIGHING_PROCEDURE_TEMPLATES_SHAPE",
                "SAMPLE_MODELS_SHAPE"
            ]
        );
    }

    #[test]
    fn a_column_without_a_comment_has_no_label() {
        let database = crate::gate::fixture("CREATE TABLE weighings (mass_kg DOUBLE PRECISION);");
        let table = database
            .table_by_target(TargetName::new("weighings", false), IdentifierCase::AsWritten)
            .unwrap()
            .unwrap();
        let column = table.columns(&database).unwrap().next().unwrap();
        assert_eq!(
            ColumnShape::of(column, true, &database).unwrap(),
            ColumnShape {
                name: "mass_kg".to_owned(),
                label: None,
                sql_type: SqlType::DoublePrecision,
                unit: Some(Unit::Kilogram),
                required: true,
            }
        );
    }

    fn parsed(sql: &str) -> PgDieselDatabase {
        crate::gate::fixture(sql)
    }

    fn parsed_table<'db>(database: &'db PgDieselDatabase, name: &str) -> &'db PgTable {
        database
            .table_by_target(TargetName::new(name, false), IdentifierCase::AsWritten)
            .unwrap()
            .unwrap()
    }

    #[test]
    fn a_slot_role_reads_the_cast_literal_postgresql_stores() {
        let database = parsed(
            "CREATE TABLE slots (role_id TEXT GENERATED ALWAYS AS ('consumed'::text) STORED);",
        );
        let column = parsed_table(&database, "slots").columns(&database).unwrap().next().unwrap();
        assert_eq!(SlotRole::of(column), SlotRole::Consumed);
    }

    #[test]
    #[should_panic(expected = "`role_id` generates no slot role")]
    fn a_slot_role_that_varies_by_row_is_refused() {
        let database = parsed(
            "CREATE TABLE slots (
                 kind INT,
                 role_id TEXT GENERATED ALWAYS AS (CASE WHEN kind = 1 THEN 'consumed' WHEN kind = 2 THEN 'produced' END) STORED
             );",
        );
        let column = parsed_table(&database, "slots")
            .columns(&database)
            .unwrap()
            .find(|column| column.column_name() == "role_id")
            .unwrap();
        SlotRole::of(column);
    }

    #[test]
    fn the_stored_completion_check_requires_its_column() {
        let database = parsed(
            "CREATE TABLE statuses (id TEXT PRIMARY KEY);
             CREATE TABLE weighings (
                 status_id TEXT NOT NULL REFERENCES statuses (id),
                 mass_kg DOUBLE PRECISION,
                 volume_l DOUBLE PRECISION,
                 CHECK (((status_id <> 'completed'::text) OR (mass_kg IS NOT NULL))),
                 CHECK (((status_id <> 'planned'::text) OR (volume_l IS NOT NULL)))
             );",
        );
        let required = user_columns(parsed_table(&database, "weighings"), &database)
            .unwrap()
            .into_iter()
            .map(|shape| (shape.name, shape.required))
            .collect::<Vec<_>>();
        assert_eq!(required, [("mass_kg".to_owned(), true), ("volume_l".to_owned(), false)]);
    }

    #[test]
    fn a_bare_geography_is_a_point_only_under_the_point_4326_modifier() {
        assert_eq!(
            SqlType::named("GEOGRAPHY", Some(TypeModifier::Modified(1_107_460))),
            Some(SqlType::GeographyPoint)
        );
        for typmod in [
            None,
            Some(TypeModifier::Unmodified),
            Some(TypeModifier::Modified(1_107_462)),
            Some(TypeModifier::Modified(1_160_708)),
        ] {
            assert_eq!(SqlType::named("GEOGRAPHY", typmod), None, "{typmod:?}");
        }
    }

    #[test]
    fn tables_other_than_asset_models_have_no_asset_model_shape() {
        for name in ["asset_models", "samples", "procedures"] {
            assert_eq!(asset_model_shape(table(name), &SCHEMA.database).unwrap(), None, "{name}");
        }
    }
}
