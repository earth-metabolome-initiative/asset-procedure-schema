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
    ::diesel::Queryable,
    ::diesel::Selectable,
    ::diesel::Identifiable,
    ::diesel_builders::prelude::TableModel,
)]
/// Catalog of mass spectrometer model definitions.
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
#[diesel(table_name = mass_spectrometer_models)]
pub struct MassSpectrometerModel {
    /// Namespace this row's identifier lives in.
    #[infallible]
    #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
    namespace_id: ::rosetta_uuid::Uuid,
    /// Stable model identifier inherited from physical_asset_models.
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
    /// Archive state inherited from this resource.
    #[same_as(aps_physical_asset_models::physical_asset_models::archived)]
    #[table_model(database_default)]
    #[infallible]
    archived: bool,
}
::diesel_builders::prelude::unique_index!(
    mass_spectrometer_models::namespace_id,
    mass_spectrometer_models::id,
    mass_spectrometer_models::organization_namespace_id,
    mass_spectrometer_models::organization_id
);
::diesel_builders::prelude::unique_index!(
    mass_spectrometer_models::namespace_id,
    mass_spectrometer_models::id,
    mass_spectrometer_models::archived,
    mass_spectrometer_models::organization_namespace_id,
    mass_spectrometer_models::organization_id
);
impl ::diesel_builders::GetColumn<aps_asset_models::asset_models::namespace_id>
    for MassSpectrometerModel
{
    fn get_column_ref(
        &self,
    ) -> &<mass_spectrometer_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
    {
        &self.namespace_id
    }
}
impl ::diesel_builders::GetColumn<aps_asset_models::asset_models::id> for MassSpectrometerModel {
    fn get_column_ref(
        &self,
    ) -> &<mass_spectrometer_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
        &self.id
    }
}
impl ::diesel_builders::GetColumn<aps_physical_asset_models::physical_asset_models::namespace_id>
    for MassSpectrometerModel
{
    fn get_column_ref(
        &self,
    ) -> &<mass_spectrometer_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
    {
        &self.namespace_id
    }
}
impl ::diesel_builders::GetColumn<aps_physical_asset_models::physical_asset_models::id>
    for MassSpectrometerModel
{
    fn get_column_ref(
        &self,
    ) -> &<mass_spectrometer_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
        &self.id
    }
}
impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id>
    for MassSpectrometerModel
{
    fn get_column_ref(
        &self,
    ) -> &<mass_spectrometer_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
    {
        &self.namespace_id
    }
}
impl ::diesel_builders::GetColumn<aps_resources::resources::id> for MassSpectrometerModel {
    fn get_column_ref(
        &self,
    ) -> &<mass_spectrometer_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
        &self.id
    }
}
impl MassSpectrometerModel {
    /// Returns the primary key of this row.
    #[inline]
    #[must_use]
    pub fn key(&self) -> MassSpectrometerModelKey {
        MassSpectrometerModelKey { namespace_id: self.namespace_id, id: self.id }
    }
}
/// The primary key of a row of `mass_spectrometer_models`.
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
pub struct MassSpectrometerModelKey {
    /// The `namespace_id` column of the key.
    pub namespace_id: ::rosetta_uuid::Uuid,
    /// The `id` column of the key.
    pub id: ::rosetta_uuid::Uuid,
}
/// Sets the primary key of a `mass_spectrometer_models` row from one key on its
/// builder.
pub trait SetMassSpectrometerModelKey: Sized {
    /// Sets every column of the primary key from `key`.
    fn key_ref(&mut self, key: MassSpectrometerModelKey) -> &mut Self;
    /// Sets every column of the primary key from `key`.
    #[inline]
    #[must_use]
    fn key(mut self, key: MassSpectrometerModelKey) -> Self {
        self.key_ref(key);
        self
    }
}
impl<T> SetMassSpectrometerModelKey for T
where
    T: ::diesel::associations::HasTable<Table = mass_spectrometer_models::table>
        + ::diesel_builders::SetColumn<mass_spectrometer_models::namespace_id>
        + ::diesel_builders::SetColumn<mass_spectrometer_models::id>
        + ::diesel_builders::SetColumn<::aps_asset_models::asset_models::namespace_id>
        + ::diesel_builders::SetColumn<::aps_asset_models::asset_models::id>
        + ::diesel_builders::SetColumn<
            ::aps_physical_asset_models::physical_asset_models::namespace_id,
        > + ::diesel_builders::SetColumn<::aps_physical_asset_models::physical_asset_models::id>
        + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
        + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
{
    #[inline]
    fn key_ref(&mut self, key: MassSpectrometerModelKey) -> &mut Self {
        ::diesel_builders::SetColumn::<mass_spectrometer_models::namespace_id>::set_column(
            self,
            key.namespace_id,
        );
        ::diesel_builders::SetColumn::<mass_spectrometer_models::id>::set_column(self, key.id);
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
impl From<MassSpectrometerModelKey> for ::aps_asset_models::AssetModelKey {
    #[inline]
    fn from(key: MassSpectrometerModelKey) -> Self {
        Self { namespace_id: key.namespace_id, id: key.id }
    }
}
impl From<MassSpectrometerModelKey> for ::aps_physical_asset_models::PhysicalAssetModelKey {
    #[inline]
    fn from(key: MassSpectrometerModelKey) -> Self {
        Self { namespace_id: key.namespace_id, id: key.id }
    }
}
impl From<MassSpectrometerModelKey> for ::aps_resources::ResourceKey {
    #[inline]
    fn from(key: MassSpectrometerModelKey) -> Self {
        Self { namespace_id: key.namespace_id, id: key.id }
    }
}
impl ::diesel::expression_methods::EqAll<MassSpectrometerModelKey>
    for (mass_spectrometer_models::namespace_id, mass_spectrometer_models::id)
{
    type Output = <(
        mass_spectrometer_models::namespace_id,
        mass_spectrometer_models::id,
    ) as ::diesel::expression_methods::EqAll<
        (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
    >>::Output;
    #[inline]
    fn eq_all(self, key: MassSpectrometerModelKey) -> Self::Output {
        ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
    }
}
/// Shape of `mass_spectrometer_models` the procedure runner renders.
pub const MASS_SPECTROMETER_MODELS_SHAPE: procedure_like::shape::AssetModelShape =
    procedure_like::shape::AssetModelShape {
        table_name: "mass_spectrometer_models",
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
::diesel::allow_tables_to_appear_in_same_query!(
    mass_spectrometer_models,
    ::aps_asset_models::asset_models
);
::diesel::allow_tables_to_appear_in_same_query!(
    mass_spectrometer_models,
    ::aps_physical_asset_models::physical_asset_models
);
::diesel::allow_tables_to_appear_in_same_query!(
    mass_spectrometer_models,
    ::aps_resources::resources
);
