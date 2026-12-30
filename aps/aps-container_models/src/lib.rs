#![allow(ambiguous_glob_reexports, reason = "TableModel trait names can collide across tables")]
extern crate self as aps_container_models;
pub mod container_models_model {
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
    /// Catalog of reusable container models for physical container assets.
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
    #[diesel(table_name = container_models)]
    pub struct ContainerModel {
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
        /// Archive state inherited from this resource.
        #[same_as(aps_physical_asset_models::physical_asset_models::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        container_models::namespace_id,
        container_models::id,
        container_models::archived,
        container_models::organization_namespace_id,
        container_models::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        container_models::namespace_id,
        container_models::id,
        container_models::organization_namespace_id,
        container_models::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        container_models::namespace_id,
        container_models::id,
        container_models::archived
    );
    impl ::diesel_builders::GetColumn<aps_asset_models::asset_models::namespace_id> for ContainerModel {
        fn get_column_ref(
            &self,
        ) -> &<container_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_asset_models::asset_models::id> for ContainerModel {
        fn get_column_ref(
            &self,
        ) -> &<container_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl
        ::diesel_builders::GetColumn<aps_physical_asset_models::physical_asset_models::namespace_id>
        for ContainerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<container_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_physical_asset_models::physical_asset_models::id>
        for ContainerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<container_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id> for ContainerModel {
        fn get_column_ref(
            &self,
        ) -> &<container_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for ContainerModel {
        fn get_column_ref(
            &self,
        ) -> &<container_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ContainerModel {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ContainerModelKey {
            ContainerModelKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `container_models`.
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
    pub struct ContainerModelKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `container_models` row from one key on its
    /// builder.
    pub trait SetContainerModelKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ContainerModelKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ContainerModelKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetContainerModelKey for T
    where
        T: ::diesel::associations::HasTable<Table = container_models::table>
            + ::diesel_builders::SetColumn<container_models::namespace_id>
            + ::diesel_builders::SetColumn<container_models::id>
            + ::diesel_builders::SetColumn<::aps_asset_models::asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_asset_models::asset_models::id>
            + ::diesel_builders::SetColumn<
                ::aps_physical_asset_models::physical_asset_models::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_physical_asset_models::physical_asset_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ContainerModelKey) -> &mut Self {
            ::diesel_builders::SetColumn::<container_models::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<container_models::id>::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_asset_models::asset_models::namespace_id,
            >::set_column(self, key.namespace_id);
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
            ::diesel_builders::SetColumn::<::aps_resources::resources::id>::set_column(
                self, key.id,
            );
            self
        }
    }
    impl From<ContainerModelKey> for ::aps_asset_models::AssetModelKey {
        #[inline]
        fn from(key: ContainerModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<ContainerModelKey> for ::aps_physical_asset_models::PhysicalAssetModelKey {
        #[inline]
        fn from(key: ContainerModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<ContainerModelKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: ContainerModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<ContainerModelKey>
        for (container_models::namespace_id, container_models::id)
    {
        type Output = <(
            container_models::namespace_id,
            container_models::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: ContainerModelKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Shape of `container_models` the procedure runner renders.
    pub const CONTAINER_MODELS_SHAPE: procedure_like::shape::AssetModelShape =
        procedure_like::shape::AssetModelShape {
            table_name: "container_models",
            asset_table_name: "containers",
            model_column: "container_model_id",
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
                    label: Some("Organization containing this resource."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "container_model_namespace_id",
                    label: Some("Namespace of `container_model_id`."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "container_model_id",
                    label: Some("Container model instantiated by this physical container."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "container_model_organization_namespace_id",
                    label: Some("Namespace of `container_model_organization_id`."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "container_model_organization_id",
                    label: Some(
                        "connetto organization owning the row named by `container_model_id`.",
                    ),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
            ],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        container_models,
        ::aps_asset_models::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        container_models,
        ::aps_physical_asset_models::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(container_models, ::aps_resources::resources);
}
pub use container_models_model::*;
pub mod volumetric_container_models_model {
    #[derive(
        Copy,
        Clone,
        Debug,
        PartialOrd,
        PartialEq,
        ::serde::Serialize,
        ::serde::Deserialize,
        ::diesel::Queryable,
        ::diesel::Selectable,
        ::diesel::Identifiable,
        ::diesel_builders::prelude::TableModel,
    )]
    /// Specialization of container models with known maximum volume.
    #[table_model(ancestors(
        aps_resources::resources,
        aps_asset_models::asset_models,
        aps_physical_asset_models::physical_asset_models,
        aps_container_models::container_models
    ))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_container_models::container_models::namespace_id,
                ::aps_container_models::container_models::id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = volumetric_container_models)]
    pub struct VolumetricContainerModel {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Stable model identifier inherited from `container_models`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[same_as(aps_container_models::container_models::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing this resource.
        #[same_as(aps_container_models::container_models::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Maximum internal volume.
        volume_l: f64,
        /// Whether a transfer template or a run relies on the volume, which
        /// then stays as it is.
        #[table_model(database_default)]
        #[infallible]
        in_use: bool,
        /// Archive state inherited from this resource.
        #[same_as(aps_container_models::container_models::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        volumetric_container_models::namespace_id,
        volumetric_container_models::id,
        volumetric_container_models::organization_namespace_id,
        volumetric_container_models::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        volumetric_container_models::namespace_id,
        volumetric_container_models::id,
        volumetric_container_models::archived,
        volumetric_container_models::organization_namespace_id,
        volumetric_container_models::organization_id
    );
    impl ::diesel_builders::ValidateColumn<volumetric_container_models::volume_l>
        for <volumetric_container_models::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(volume_l: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if ::sql_values::postgres::PgFloat8::from(*volume_l)
                <= ::sql_values::postgres::PgFloat8::from(0f64)
            {
                return Err(
                    ::validation_errors::ValidationError::strictly_greater_than_value(
                        <crate::volumetric_container_models::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::volumetric_container_models::volume_l::NAME,
                        0f64,
                    ),
                );
            }
            if ::sql_values::postgres::PgFloat8::from(*volume_l)
                >= ::sql_values::postgres::PgFloat8::from(f64::INFINITY)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::volumetric_container_models::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::volumetric_container_models::volume_l::NAME],
                        "volume_l < 'Infinity'::DOUBLE PRECISION",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::GetColumn<aps_asset_models::asset_models::namespace_id>
        for VolumetricContainerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<volumetric_container_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_asset_models::asset_models::id> for VolumetricContainerModel {
        fn get_column_ref(
            &self,
        ) -> &<volumetric_container_models::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_container_models::container_models::namespace_id>
        for VolumetricContainerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<volumetric_container_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_container_models::container_models::id>
        for VolumetricContainerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<volumetric_container_models::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl
        ::diesel_builders::GetColumn<aps_physical_asset_models::physical_asset_models::namespace_id>
        for VolumetricContainerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<volumetric_container_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_physical_asset_models::physical_asset_models::id>
        for VolumetricContainerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<volumetric_container_models::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id>
        for VolumetricContainerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<volumetric_container_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for VolumetricContainerModel {
        fn get_column_ref(
            &self,
        ) -> &<volumetric_container_models::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl VolumetricContainerModel {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> VolumetricContainerModelKey {
            VolumetricContainerModelKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `volumetric_container_models`.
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
    pub struct VolumetricContainerModelKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `volumetric_container_models` row from one key
    /// on its builder.
    pub trait SetVolumetricContainerModelKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: VolumetricContainerModelKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: VolumetricContainerModelKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetVolumetricContainerModelKey for T
    where
        T: ::diesel::associations::HasTable<Table = volumetric_container_models::table>
            + ::diesel_builders::SetColumn<volumetric_container_models::namespace_id>
            + ::diesel_builders::SetColumn<volumetric_container_models::id>
            + ::diesel_builders::SetColumn<::aps_asset_models::asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_asset_models::asset_models::id>
            + ::diesel_builders::SetColumn<::aps_container_models::container_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_container_models::container_models::id>
            + ::diesel_builders::SetColumn<
                ::aps_physical_asset_models::physical_asset_models::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_physical_asset_models::physical_asset_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: VolumetricContainerModelKey) -> &mut Self {
            ::diesel_builders::SetColumn::<volumetric_container_models::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<volumetric_container_models::id>::set_column(
                self, key.id,
            );
            ::diesel_builders::SetColumn::<
                ::aps_asset_models::asset_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<::aps_asset_models::asset_models::id>::set_column(
                self, key.id,
            );
            ::diesel_builders::SetColumn::<
                ::aps_container_models::container_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_container_models::container_models::id,
            >::set_column(self, key.id);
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
            ::diesel_builders::SetColumn::<::aps_resources::resources::id>::set_column(
                self, key.id,
            );
            self
        }
    }
    impl From<VolumetricContainerModelKey> for ::aps_asset_models::AssetModelKey {
        #[inline]
        fn from(key: VolumetricContainerModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<VolumetricContainerModelKey> for ::aps_container_models::ContainerModelKey {
        #[inline]
        fn from(key: VolumetricContainerModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<VolumetricContainerModelKey> for ::aps_physical_asset_models::PhysicalAssetModelKey {
        #[inline]
        fn from(key: VolumetricContainerModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<VolumetricContainerModelKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: VolumetricContainerModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<VolumetricContainerModelKey>
        for (volumetric_container_models::namespace_id, volumetric_container_models::id)
    {
        type Output = <(
            volumetric_container_models::namespace_id,
            volumetric_container_models::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: VolumetricContainerModelKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Shape of `volumetric_container_models` the procedure runner renders.
    pub const VOLUMETRIC_CONTAINER_MODELS_SHAPE: procedure_like::shape::AssetModelShape =
        procedure_like::shape::AssetModelShape {
            table_name: "volumetric_container_models",
            asset_table_name: "volumetric_containers",
            model_column: "volumetric_container_model_id",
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
                    label: Some("Organization containing this resource."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "volumetric_container_model_namespace_id",
                    label: Some("Namespace of `volumetric_container_model_id`."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "volumetric_container_model_id",
                    label: Some("Volumetric model instantiated by this container."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "volumetric_container_model_organization_namespace_id",
                    label: Some("Namespace of `volumetric_container_model_organization_id`."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "volumetric_container_model_organization_id",
                    label: Some(
                        "connetto organization owning the row named by `volumetric_container_model_id`.",
                    ),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
            ],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        volumetric_container_models,
        ::aps_asset_models::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        volumetric_container_models,
        ::aps_container_models::container_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        volumetric_container_models,
        ::aps_physical_asset_models::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        volumetric_container_models,
        ::aps_resources::resources
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        volumetric_container_models,
        ::aps_container_models::weighed_container_models
    );
}
pub use volumetric_container_models_model::*;
pub mod weighed_container_models_model {
    #[derive(
        Copy,
        Clone,
        Debug,
        PartialOrd,
        PartialEq,
        ::serde::Serialize,
        ::serde::Deserialize,
        ::diesel::Queryable,
        ::diesel::Selectable,
        ::diesel::Identifiable,
        ::diesel_builders::prelude::TableModel,
    )]
    /// Specialization of container models with known empty mass.
    #[table_model(ancestors(
        aps_resources::resources,
        aps_asset_models::asset_models,
        aps_physical_asset_models::physical_asset_models,
        aps_container_models::container_models
    ))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_container_models::container_models::namespace_id,
                ::aps_container_models::container_models::id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = weighed_container_models)]
    pub struct WeighedContainerModel {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Stable model identifier inherited from `container_models`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[same_as(aps_container_models::container_models::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing this resource.
        #[same_as(aps_container_models::container_models::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Empty container mass.
        mass_kg: f64,
        /// Archive state inherited from this resource.
        #[same_as(aps_container_models::container_models::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
    }
    impl ::diesel_builders::ValidateColumn<weighed_container_models::mass_kg>
        for <weighed_container_models::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(mass_kg: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if ::sql_values::postgres::PgFloat8::from(*mass_kg)
                <= ::sql_values::postgres::PgFloat8::from(0f64)
            {
                return Err(
                    ::validation_errors::ValidationError::strictly_greater_than_value(
                        <crate::weighed_container_models::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        crate::weighed_container_models::mass_kg::NAME,
                        0f64,
                    ),
                );
            }
            if ::sql_values::postgres::PgFloat8::from(*mass_kg)
                >= ::sql_values::postgres::PgFloat8::from(f64::INFINITY)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::weighed_container_models::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::weighed_container_models::mass_kg::NAME],
                        "mass_kg < 'Infinity'::DOUBLE PRECISION",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::GetColumn<aps_asset_models::asset_models::namespace_id>
        for WeighedContainerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<weighed_container_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_asset_models::asset_models::id> for WeighedContainerModel {
        fn get_column_ref(
            &self,
        ) -> &<weighed_container_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_container_models::container_models::namespace_id>
        for WeighedContainerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<weighed_container_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_container_models::container_models::id>
        for WeighedContainerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<weighed_container_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl
        ::diesel_builders::GetColumn<aps_physical_asset_models::physical_asset_models::namespace_id>
        for WeighedContainerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<weighed_container_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_physical_asset_models::physical_asset_models::id>
        for WeighedContainerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<weighed_container_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id>
        for WeighedContainerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<weighed_container_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for WeighedContainerModel {
        fn get_column_ref(
            &self,
        ) -> &<weighed_container_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl WeighedContainerModel {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> WeighedContainerModelKey {
            WeighedContainerModelKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `weighed_container_models`.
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
    pub struct WeighedContainerModelKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `weighed_container_models` row from one key on
    /// its builder.
    pub trait SetWeighedContainerModelKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: WeighedContainerModelKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: WeighedContainerModelKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetWeighedContainerModelKey for T
    where
        T: ::diesel::associations::HasTable<Table = weighed_container_models::table>
            + ::diesel_builders::SetColumn<weighed_container_models::namespace_id>
            + ::diesel_builders::SetColumn<weighed_container_models::id>
            + ::diesel_builders::SetColumn<::aps_asset_models::asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_asset_models::asset_models::id>
            + ::diesel_builders::SetColumn<::aps_container_models::container_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_container_models::container_models::id>
            + ::diesel_builders::SetColumn<
                ::aps_physical_asset_models::physical_asset_models::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_physical_asset_models::physical_asset_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: WeighedContainerModelKey) -> &mut Self {
            ::diesel_builders::SetColumn::<weighed_container_models::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<weighed_container_models::id>::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_asset_models::asset_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<::aps_asset_models::asset_models::id>::set_column(
                self, key.id,
            );
            ::diesel_builders::SetColumn::<
                ::aps_container_models::container_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_container_models::container_models::id,
            >::set_column(self, key.id);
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
            ::diesel_builders::SetColumn::<::aps_resources::resources::id>::set_column(
                self, key.id,
            );
            self
        }
    }
    impl From<WeighedContainerModelKey> for ::aps_asset_models::AssetModelKey {
        #[inline]
        fn from(key: WeighedContainerModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<WeighedContainerModelKey> for ::aps_container_models::ContainerModelKey {
        #[inline]
        fn from(key: WeighedContainerModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<WeighedContainerModelKey> for ::aps_physical_asset_models::PhysicalAssetModelKey {
        #[inline]
        fn from(key: WeighedContainerModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<WeighedContainerModelKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: WeighedContainerModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<WeighedContainerModelKey>
        for (weighed_container_models::namespace_id, weighed_container_models::id)
    {
        type Output = <(
            weighed_container_models::namespace_id,
            weighed_container_models::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: WeighedContainerModelKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Shape of `weighed_container_models` the procedure runner renders.
    pub const WEIGHED_CONTAINER_MODELS_SHAPE: procedure_like::shape::AssetModelShape =
        procedure_like::shape::AssetModelShape {
            table_name: "weighed_container_models",
            asset_table_name: "containers",
            model_column: "container_model_id",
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
                    label: Some("Organization containing this resource."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "container_model_namespace_id",
                    label: Some("Namespace of `container_model_id`."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "container_model_id",
                    label: Some("Container model instantiated by this physical container."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "container_model_organization_namespace_id",
                    label: Some("Namespace of `container_model_organization_id`."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "container_model_organization_id",
                    label: Some(
                        "connetto organization owning the row named by `container_model_id`.",
                    ),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
            ],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        weighed_container_models,
        ::aps_asset_models::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        weighed_container_models,
        ::aps_container_models::container_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        weighed_container_models,
        ::aps_physical_asset_models::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        weighed_container_models,
        ::aps_resources::resources
    );
}
pub use weighed_container_models_model::*;
pub mod weighed_volumetric_container_models_model {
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
    /// Container models with both empty mass and maximum volume.
    #[table_model(ancestors(
        aps_resources::resources,
        aps_asset_models::asset_models,
        aps_physical_asset_models::physical_asset_models,
        aps_container_models::container_models,
        aps_container_models::volumetric_container_models,
        aps_container_models::weighed_container_models
    ))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_container_models::volumetric_container_models::namespace_id,
                ::aps_container_models::volumetric_container_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_container_models::weighed_container_models::namespace_id,
                ::aps_container_models::weighed_container_models::id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = weighed_volumetric_container_models)]
    pub struct WeighedVolumetricContainerModel {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Model shared by the weighed and volumetric subtypes.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[same_as(aps_container_models::volumetric_container_models::organization_namespace_id)]
        #[same_as(aps_container_models::weighed_container_models::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing this resource.
        #[same_as(aps_container_models::volumetric_container_models::organization_id)]
        #[same_as(aps_container_models::weighed_container_models::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Archive state inherited from this resource.
        #[same_as(aps_container_models::volumetric_container_models::archived)]
        #[same_as(aps_container_models::weighed_container_models::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
    }
    impl ::diesel_builders::GetColumn<aps_asset_models::asset_models::namespace_id>
        for WeighedVolumetricContainerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<weighed_volumetric_container_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_asset_models::asset_models::id>
        for WeighedVolumetricContainerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<weighed_volumetric_container_models::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_container_models::container_models::namespace_id>
        for WeighedVolumetricContainerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<weighed_volumetric_container_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_container_models::container_models::id>
        for WeighedVolumetricContainerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<weighed_volumetric_container_models::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl
        ::diesel_builders::GetColumn<aps_physical_asset_models::physical_asset_models::namespace_id>
        for WeighedVolumetricContainerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<weighed_volumetric_container_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_physical_asset_models::physical_asset_models::id>
        for WeighedVolumetricContainerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<weighed_volumetric_container_models::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id>
        for WeighedVolumetricContainerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<weighed_volumetric_container_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id>
        for WeighedVolumetricContainerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<weighed_volumetric_container_models::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl
        ::diesel_builders::GetColumn<
            aps_container_models::volumetric_container_models::namespace_id,
        > for WeighedVolumetricContainerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<weighed_volumetric_container_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_container_models::volumetric_container_models::id>
        for WeighedVolumetricContainerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<weighed_volumetric_container_models::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_container_models::weighed_container_models::namespace_id>
        for WeighedVolumetricContainerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<weighed_volumetric_container_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_container_models::weighed_container_models::id>
        for WeighedVolumetricContainerModel
    {
        fn get_column_ref(
            &self,
        ) -> &<weighed_volumetric_container_models::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl WeighedVolumetricContainerModel {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> WeighedVolumetricContainerModelKey {
            WeighedVolumetricContainerModelKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `weighed_volumetric_container_models`.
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
    pub struct WeighedVolumetricContainerModelKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `weighed_volumetric_container_models` row from
    /// one key on its builder.
    pub trait SetWeighedVolumetricContainerModelKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: WeighedVolumetricContainerModelKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: WeighedVolumetricContainerModelKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetWeighedVolumetricContainerModelKey for T
    where
        T: ::diesel::associations::HasTable<Table = weighed_volumetric_container_models::table>
            + ::diesel_builders::SetColumn<weighed_volumetric_container_models::namespace_id>
            + ::diesel_builders::SetColumn<weighed_volumetric_container_models::id>
            + ::diesel_builders::SetColumn<::aps_asset_models::asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_asset_models::asset_models::id>
            + ::diesel_builders::SetColumn<::aps_container_models::container_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_container_models::container_models::id>
            + ::diesel_builders::SetColumn<
                ::aps_physical_asset_models::physical_asset_models::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_physical_asset_models::physical_asset_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>
            + ::diesel_builders::SetColumn<
                ::aps_container_models::volumetric_container_models::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_container_models::volumetric_container_models::id>
            + ::diesel_builders::SetColumn<
                ::aps_container_models::weighed_container_models::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_container_models::weighed_container_models::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: WeighedVolumetricContainerModelKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                weighed_volumetric_container_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<weighed_volumetric_container_models::id>::set_column(
                self, key.id,
            );
            ::diesel_builders::SetColumn::<
                ::aps_asset_models::asset_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<::aps_asset_models::asset_models::id>::set_column(
                self, key.id,
            );
            ::diesel_builders::SetColumn::<
                ::aps_container_models::container_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_container_models::container_models::id,
            >::set_column(self, key.id);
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
            ::diesel_builders::SetColumn::<::aps_resources::resources::id>::set_column(
                self, key.id,
            );
            ::diesel_builders::SetColumn::<
                ::aps_container_models::volumetric_container_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_container_models::volumetric_container_models::id,
            >::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_container_models::weighed_container_models::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_container_models::weighed_container_models::id,
            >::set_column(self, key.id);
            self
        }
    }
    impl From<WeighedVolumetricContainerModelKey> for ::aps_asset_models::AssetModelKey {
        #[inline]
        fn from(key: WeighedVolumetricContainerModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<WeighedVolumetricContainerModelKey> for ::aps_container_models::ContainerModelKey {
        #[inline]
        fn from(key: WeighedVolumetricContainerModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<WeighedVolumetricContainerModelKey>
        for ::aps_physical_asset_models::PhysicalAssetModelKey
    {
        #[inline]
        fn from(key: WeighedVolumetricContainerModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<WeighedVolumetricContainerModelKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: WeighedVolumetricContainerModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<WeighedVolumetricContainerModelKey>
        for ::aps_container_models::VolumetricContainerModelKey
    {
        #[inline]
        fn from(key: WeighedVolumetricContainerModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<WeighedVolumetricContainerModelKey> for ::aps_container_models::WeighedContainerModelKey {
        #[inline]
        fn from(key: WeighedVolumetricContainerModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<WeighedVolumetricContainerModelKey>
        for (
            weighed_volumetric_container_models::namespace_id,
            weighed_volumetric_container_models::id,
        )
    {
        type Output =
            <(
                weighed_volumetric_container_models::namespace_id,
                weighed_volumetric_container_models::id,
            ) as ::diesel::expression_methods::EqAll<(
                ::rosetta_uuid::Uuid,
                ::rosetta_uuid::Uuid,
            )>>::Output;
        #[inline]
        fn eq_all(self, key: WeighedVolumetricContainerModelKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Shape of `weighed_volumetric_container_models` the procedure runner
    /// renders.
    pub const WEIGHED_VOLUMETRIC_CONTAINER_MODELS_SHAPE: procedure_like::shape::AssetModelShape =
        procedure_like::shape::AssetModelShape {
            table_name: "weighed_volumetric_container_models",
            asset_table_name: "volumetric_containers",
            model_column: "volumetric_container_model_id",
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
                    label: Some("Organization containing this resource."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "volumetric_container_model_namespace_id",
                    label: Some("Namespace of `volumetric_container_model_id`."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "volumetric_container_model_id",
                    label: Some("Volumetric model instantiated by this container."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "volumetric_container_model_organization_namespace_id",
                    label: Some("Namespace of `volumetric_container_model_organization_id`."),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
                procedure_like::shape::ColumnShape {
                    name: "volumetric_container_model_organization_id",
                    label: Some(
                        "connetto organization owning the row named by `volumetric_container_model_id`.",
                    ),
                    sql_type: procedure_like::shape::SqlType::Uuid,
                    unit: None,
                    required: true,
                },
            ],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        weighed_volumetric_container_models,
        ::aps_asset_models::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        weighed_volumetric_container_models,
        ::aps_container_models::container_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        weighed_volumetric_container_models,
        ::aps_physical_asset_models::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        weighed_volumetric_container_models,
        ::aps_resources::resources
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        weighed_volumetric_container_models,
        ::aps_container_models::volumetric_container_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        weighed_volumetric_container_models,
        ::aps_container_models::weighed_container_models
    );
}
pub use weighed_volumetric_container_models_model::*;
