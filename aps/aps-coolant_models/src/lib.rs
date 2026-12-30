#[derive(
    Clone,
    Debug,
    Hash,
    Ord,
    PartialOrd,
    Eq,
    PartialEq,
    ::serde::Serialize,
    ::serde::Deserialize,
    ::diesel::Queryable,
    ::diesel::Selectable,
    ::diesel::Identifiable,
    ::diesel_builders::prelude::TableModel,
)]
/// Catalog of coolants, each with the chemical symbol a vessel holding it
/// shows.
#[table_model(ancestors(
    aps_resources::resources,
    aps_asset_models::asset_models,
    aps_physical_asset_models::physical_asset_models
))]
#[table_model(error = ::validation_errors::ValidationError)]
#[diesel(primary_key(namespace_id, id))]
#[table_model(
    foreign_key(
        (namespace_id, id),
        (
            ::aps_physical_asset_models::physical_asset_models::namespace_id,
            ::aps_physical_asset_models::physical_asset_models::id
        )
    )
)]
#[table_model(default(
    aps_resources::resources::kind,
    ::aps_authz_resource_kind::ResourceKind::Ownable
))]
#[diesel(table_name = coolant_models)]
pub struct CoolantModel {
    /// Namespace this row's identifier lives in.
    #[infallible]
    #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
    namespace_id: ::rosetta_uuid::Uuid,
    /// Stable model identifier inherited from `physical_asset_models`.
    #[infallible]
    #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
    id: ::rosetta_uuid::Uuid,
    /// Namespace of `organization_id`.
    #[same_as(aps_physical_asset_models::physical_asset_models::organization_namespace_id)]
    #[infallible]
    #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
    organization_namespace_id: ::rosetta_uuid::Uuid,
    /// Organization containing this resource.
    #[same_as(aps_physical_asset_models::physical_asset_models::organization_id)]
    #[infallible]
    #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
    organization_id: ::rosetta_uuid::Uuid,
    /// Chemical symbol of the coolant, such as `N₂` or `Ar`, absent for a
    /// coolant without one such as dry ice. A child model is another substance
    /// and does not inherit it.
    symbol: Option<String>,
    /// Archive state inherited from this resource.
    #[same_as(aps_physical_asset_models::physical_asset_models::archived)]
    #[table_model(database_default)]
    #[infallible]
    archived: bool,
}
::diesel_builders::prelude::unique_index!(
    coolant_models::namespace_id,
    coolant_models::id,
    coolant_models::archived
);
impl ::diesel_builders::ValidateColumn<coolant_models::symbol>
    for <coolant_models::table as ::diesel_builders::TableExt>::NewValues
{
    type Error = ::validation_errors::ValidationError;
    #[inline]
    fn validate_column(symbol: &String) -> Result<(), Self::Error> {
        use diesel::Column;
        if !({
            static PATTERN: ::std::sync::LazyLock<::regex::Regex> = ::std::sync::LazyLock::new(
                || {
                    ::regex::Regex::new(
                        "(?:\\A[\0-\u{8}\u{e}-\u{1f}!-\u{84}\u{86}-\u{9f}¡-ᙿᚁ-\u{1fff}\u{200b}-‧\u{202a}-\u{202e}‰-⁞\u{2060}-⿿、-\u{10ffff}](?:[\0-\u{10ffff}]*[\0-\u{8}\u{e}-\u{1f}!-\u{84}\u{86}-\u{9f}¡-ᙿᚁ-\u{1fff}\u{200b}-‧\u{202a}-\u{202e}‰-⁞\u{2060}-⿿、-\u{10ffff}])?\\z)",
                    )
                    .expect("synql compiled the pattern when generating this crate")
                },
            );
            PATTERN.is_match(symbol.as_str())
        }) {
            return Err(::validation_errors::ValidationError::check_violated(
                <crate::coolant_models::table as ::diesel_builders::TableExt>::TABLE_NAME,
                &[crate::coolant_models::symbol::NAME],
                "symbol ~ '^[^[:space:]](.*[^[:space:]])?$'::TEXT",
            ));
        }
        if symbol.chars().count() > 16usize {
            return Err(::validation_errors::ValidationError::exceeds_max_length(
                <crate::coolant_models::table as ::diesel_builders::TableExt>::TABLE_NAME,
                crate::coolant_models::symbol::NAME,
                16usize,
            ));
        }
        Ok(())
    }
}
impl ::diesel_builders::GetColumn<aps_asset_models::asset_models::namespace_id> for CoolantModel {
    fn get_column_ref(
        &self,
    ) -> &<coolant_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
        &self.namespace_id
    }
}
impl ::diesel_builders::GetColumn<aps_asset_models::asset_models::id> for CoolantModel {
    fn get_column_ref(
        &self,
    ) -> &<coolant_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
        &self.id
    }
}
impl ::diesel_builders::GetColumn<aps_physical_asset_models::physical_asset_models::namespace_id>
    for CoolantModel
{
    fn get_column_ref(
        &self,
    ) -> &<coolant_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
        &self.namespace_id
    }
}
impl ::diesel_builders::GetColumn<aps_physical_asset_models::physical_asset_models::id>
    for CoolantModel
{
    fn get_column_ref(
        &self,
    ) -> &<coolant_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
        &self.id
    }
}
impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id> for CoolantModel {
    fn get_column_ref(
        &self,
    ) -> &<coolant_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
        &self.namespace_id
    }
}
impl ::diesel_builders::GetColumn<aps_resources::resources::id> for CoolantModel {
    fn get_column_ref(
        &self,
    ) -> &<coolant_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
        &self.id
    }
}
impl CoolantModel {
    /// Returns the primary key of this row.
    #[inline]
    #[must_use]
    pub fn key(&self) -> CoolantModelKey {
        CoolantModelKey { namespace_id: self.namespace_id, id: self.id }
    }
}
/// The primary key of a row of `coolant_models`.
#[derive(
    Copy,
    Clone,
    Debug,
    Hash,
    Ord,
    PartialOrd,
    Eq,
    PartialEq,
    ::serde::Serialize,
    ::serde::Deserialize,
)]
pub struct CoolantModelKey {
    /// The `namespace_id` column of the key.
    pub namespace_id: ::rosetta_uuid::Uuid,
    /// The `id` column of the key.
    pub id: ::rosetta_uuid::Uuid,
}
/// Sets the primary key of a `coolant_models` row from one key on its builder.
pub trait SetCoolantModelKey: Sized {
    /// Sets every column of the primary key from `key`.
    fn key_ref(&mut self, key: CoolantModelKey) -> &mut Self;
    /// Sets every column of the primary key from `key`.
    #[inline]
    #[must_use]
    fn key(mut self, key: CoolantModelKey) -> Self {
        self.key_ref(key);
        self
    }
}
impl<T> SetCoolantModelKey for T
where
    T: ::diesel::associations::HasTable<Table = coolant_models::table>
        + ::diesel_builders::SetColumn<coolant_models::namespace_id>
        + ::diesel_builders::SetColumn<coolant_models::id>
        + ::diesel_builders::SetColumn<::aps_asset_models::asset_models::namespace_id>
        + ::diesel_builders::SetColumn<::aps_asset_models::asset_models::id>
        + ::diesel_builders::SetColumn<
            ::aps_physical_asset_models::physical_asset_models::namespace_id,
        > + ::diesel_builders::SetColumn<::aps_physical_asset_models::physical_asset_models::id>
        + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
        + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
{
    #[inline]
    fn key_ref(&mut self, key: CoolantModelKey) -> &mut Self {
        ::diesel_builders::SetColumn::<coolant_models::namespace_id>::set_column(
            self,
            key.namespace_id,
        );
        ::diesel_builders::SetColumn::<coolant_models::id>::set_column(self, key.id);
        ::diesel_builders::SetColumn::<::aps_asset_models::asset_models::namespace_id>::set_column(
            self,
            key.namespace_id,
        );
        ::diesel_builders::SetColumn::<::aps_asset_models::asset_models::id>::set_column(
            self, key.id,
        );
        ::diesel_builders::SetColumn::<
            ::aps_physical_asset_models::physical_asset_models::namespace_id,
        >::set_column(self, key.namespace_id);
        ::diesel_builders::SetColumn::<
            ::aps_physical_asset_models::physical_asset_models::id,
        >::set_column(self, key.id);
        ::diesel_builders::SetColumn::<::aps_resources::resources::namespace_id>::set_column(
            self,
            key.namespace_id,
        );
        ::diesel_builders::SetColumn::<::aps_resources::resources::id>::set_column(self, key.id);
        self
    }
}
impl From<CoolantModelKey> for ::aps_asset_models::AssetModelKey {
    #[inline]
    fn from(key: CoolantModelKey) -> Self {
        Self { namespace_id: key.namespace_id, id: key.id }
    }
}
impl From<CoolantModelKey> for ::aps_physical_asset_models::PhysicalAssetModelKey {
    #[inline]
    fn from(key: CoolantModelKey) -> Self {
        Self { namespace_id: key.namespace_id, id: key.id }
    }
}
impl From<CoolantModelKey> for ::aps_resources::ResourceKey {
    #[inline]
    fn from(key: CoolantModelKey) -> Self {
        Self { namespace_id: key.namespace_id, id: key.id }
    }
}
impl ::diesel::expression_methods::EqAll<CoolantModelKey>
    for (coolant_models::namespace_id, coolant_models::id)
{
    type Output = <(
        coolant_models::namespace_id,
        coolant_models::id,
    ) as ::diesel::expression_methods::EqAll<
        (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
    >>::Output;
    #[inline]
    fn eq_all(self, key: CoolantModelKey) -> Self::Output {
        ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
    }
}
/// Shape of `coolant_models` the procedure runner renders.
pub const COOLANT_MODELS_SHAPE: procedure_like::shape::AssetModelShape =
    procedure_like::shape::AssetModelShape {
        table_name: "coolant_models",
        asset_table_name: "physical_assets",
        model_column: "physical_asset_model_id",
        required: &[
            procedure_like::shape::ColumnShape {
                name: "organization_namespace_id",
                label: Some("Namespace of `organization_id`."),
                sql_type: procedure_like::shape::SqlType::Uuid,
                unit: None,
                required: true,
            },
            procedure_like::shape::ColumnShape {
                name: "organization_id",
                label: Some("connetto organization owning the row."),
                sql_type: procedure_like::shape::SqlType::Uuid,
                unit: None,
                required: true,
            },
            procedure_like::shape::ColumnShape {
                name: "physical_asset_model_namespace_id",
                label: Some("Namespace of `physical_asset_model_id`."),
                sql_type: procedure_like::shape::SqlType::Uuid,
                unit: None,
                required: true,
            },
            procedure_like::shape::ColumnShape {
                name: "physical_asset_model_id",
                label: Some("Model of the asset, which must be a physical asset model."),
                sql_type: procedure_like::shape::SqlType::Uuid,
                unit: None,
                required: true,
            },
            procedure_like::shape::ColumnShape {
                name: "physical_asset_model_organization_namespace_id",
                label: Some("Namespace of `physical_asset_model_organization_id`."),
                sql_type: procedure_like::shape::SqlType::Uuid,
                unit: None,
                required: true,
            },
            procedure_like::shape::ColumnShape {
                name: "physical_asset_model_organization_id",
                label: Some(
                    "connetto organization owning the row named by `physical_asset_model_id`.",
                ),
                sql_type: procedure_like::shape::SqlType::Uuid,
                unit: None,
                required: true,
            },
        ],
    };
::diesel::allow_tables_to_appear_in_same_query!(coolant_models, ::aps_asset_models::asset_models);
::diesel::allow_tables_to_appear_in_same_query!(
    coolant_models,
    ::aps_physical_asset_models::physical_asset_models
);
::diesel::allow_tables_to_appear_in_same_query!(coolant_models, ::aps_resources::resources);
