#![allow(ambiguous_glob_reexports, reason = "TableModel trait names can collide across tables")]
extern crate self as aps_packaging_models;
pub mod packaging_models_model {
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
    /// Catalog of physical asset models used as packaging.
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
    #[diesel(table_name = packaging_models)]
    pub struct PackagingModel {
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
        packaging_models::namespace_id,
        packaging_models::id,
        packaging_models::organization_namespace_id,
        packaging_models::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        packaging_models::namespace_id,
        packaging_models::id,
        packaging_models::archived,
        packaging_models::organization_namespace_id,
        packaging_models::organization_id
    );
    impl ::diesel_builders::GetColumn<aps_asset_models::asset_models::namespace_id> for PackagingModel {
        fn get_column_ref(
            &self,
        ) -> &<packaging_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_asset_models::asset_models::id> for PackagingModel {
        fn get_column_ref(
            &self,
        ) -> &<packaging_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl
        ::diesel_builders::GetColumn<aps_physical_asset_models::physical_asset_models::namespace_id>
        for PackagingModel
    {
        fn get_column_ref(
            &self,
        ) -> &<packaging_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_physical_asset_models::physical_asset_models::id>
        for PackagingModel
    {
        fn get_column_ref(
            &self,
        ) -> &<packaging_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id> for PackagingModel {
        fn get_column_ref(
            &self,
        ) -> &<packaging_models::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for PackagingModel {
        fn get_column_ref(
            &self,
        ) -> &<packaging_models::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl PackagingModel {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> PackagingModelKey {
            PackagingModelKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `packaging_models`.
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
    pub struct PackagingModelKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `packaging_models` row from one key on its
    /// builder.
    pub trait SetPackagingModelKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: PackagingModelKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: PackagingModelKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetPackagingModelKey for T
    where
        T: ::diesel::associations::HasTable<Table = packaging_models::table>
            + ::diesel_builders::SetColumn<packaging_models::namespace_id>
            + ::diesel_builders::SetColumn<packaging_models::id>
            + ::diesel_builders::SetColumn<::aps_asset_models::asset_models::namespace_id>
            + ::diesel_builders::SetColumn<::aps_asset_models::asset_models::id>
            + ::diesel_builders::SetColumn<
                ::aps_physical_asset_models::physical_asset_models::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_physical_asset_models::physical_asset_models::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: PackagingModelKey) -> &mut Self {
            ::diesel_builders::SetColumn::<packaging_models::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<packaging_models::id>::set_column(self, key.id);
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
    impl From<PackagingModelKey> for ::aps_asset_models::AssetModelKey {
        #[inline]
        fn from(key: PackagingModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<PackagingModelKey> for ::aps_physical_asset_models::PhysicalAssetModelKey {
        #[inline]
        fn from(key: PackagingModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<PackagingModelKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: PackagingModelKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<PackagingModelKey>
        for (packaging_models::namespace_id, packaging_models::id)
    {
        type Output = <(
            packaging_models::namespace_id,
            packaging_models::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: PackagingModelKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Shape of `packaging_models` the procedure runner renders.
    pub const PACKAGING_MODELS_SHAPE: procedure_like::shape::AssetModelShape =
        procedure_like::shape::AssetModelShape {
            table_name: "packaging_models",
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
        packaging_models,
        ::aps_asset_models::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        packaging_models,
        ::aps_physical_asset_models::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(packaging_models, ::aps_resources::resources);
}
pub use packaging_models_model::*;
pub mod packaging_procedure_templates_model {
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
    /// Typed slots and parameters for packaging.
    #[table_model(ancestors(
        aps_resources::resources,
        aps_procedure_templates::procedure_templates
    ))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_procedure_templates::procedure_templates::namespace_id,
                ::aps_procedure_templates::procedure_templates::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                packaged_with_slot_namespace_id,
                packaged_with_slot_id,
                namespace_id,
                id,
                packaged_with_model_namespace_id,
                packaged_with_model_id,
                packaged_with_slot_role_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_slot_roles::procedure_template_slots::namespace_id,
                ::aps_slot_roles::procedure_template_slots::id,
                ::aps_slot_roles::procedure_template_slots::procedure_template_namespace_id,
                ::aps_slot_roles::procedure_template_slots::procedure_template_id,
                ::aps_slot_roles::procedure_template_slots::asset_model_namespace_id,
                ::aps_slot_roles::procedure_template_slots::asset_model_id,
                ::aps_slot_roles::procedure_template_slots::role_id,
                ::aps_slot_roles::procedure_template_slots::organization_namespace_id,
                ::aps_slot_roles::procedure_template_slots::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                packaged_with_model_namespace_id,
                packaged_with_model_id,
                packaged_with_model_organization_namespace_id,
                packaged_with_model_organization_id
            ),
            (
                ::aps_packaging_models::packaging_models::namespace_id,
                ::aps_packaging_models::packaging_models::id,
                ::aps_packaging_models::packaging_models::organization_namespace_id,
                ::aps_packaging_models::packaging_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                packaged_with_model_namespace_id,
                packaged_with_model_id,
                packaged_with_model_archived,
                packaged_with_model_organization_namespace_id,
                packaged_with_model_organization_id
            ),
            (
                ::aps_packaging_models::packaging_models::namespace_id,
                ::aps_packaging_models::packaging_models::id,
                ::aps_packaging_models::packaging_models::archived,
                ::aps_packaging_models::packaging_models::organization_namespace_id,
                ::aps_packaging_models::packaging_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                sample_slot_namespace_id,
                sample_slot_id,
                namespace_id,
                id,
                sample_model_namespace_id,
                sample_model_id,
                sample_slot_role_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_slot_roles::procedure_template_slots::namespace_id,
                ::aps_slot_roles::procedure_template_slots::id,
                ::aps_slot_roles::procedure_template_slots::procedure_template_namespace_id,
                ::aps_slot_roles::procedure_template_slots::procedure_template_id,
                ::aps_slot_roles::procedure_template_slots::asset_model_namespace_id,
                ::aps_slot_roles::procedure_template_slots::asset_model_id,
                ::aps_slot_roles::procedure_template_slots::role_id,
                ::aps_slot_roles::procedure_template_slots::organization_namespace_id,
                ::aps_slot_roles::procedure_template_slots::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                sample_model_namespace_id,
                sample_model_id,
                sample_model_organization_namespace_id,
                sample_model_organization_id
            ),
            (
                ::aps_sample_source_models::sample_models::namespace_id,
                ::aps_sample_source_models::sample_models::id,
                ::aps_sample_source_models::sample_models::organization_namespace_id,
                ::aps_sample_source_models::sample_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                sample_model_namespace_id,
                sample_model_id,
                sample_model_archived,
                sample_model_organization_namespace_id,
                sample_model_organization_id
            ),
            (
                ::aps_sample_source_models::sample_models::namespace_id,
                ::aps_sample_source_models::sample_models::id,
                ::aps_sample_source_models::sample_models::archived,
                ::aps_sample_source_models::sample_models::organization_namespace_id,
                ::aps_sample_source_models::sample_models::organization_id
            )
        )
    )]
    #[diesel(table_name = packaging_procedure_templates)]
    pub struct PackagingProcedureTemplate {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identity shared with the parent template.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[same_as(aps_procedure_templates::procedure_templates::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing the parent resource.
        #[same_as(aps_procedure_templates::procedure_templates::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `packaged_with_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        packaged_with_slot_namespace_id: ::rosetta_uuid::Uuid,
        /// Slot declaring the `packaged_with` assets.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        packaged_with_slot_id: ::rosetta_uuid::Uuid,
        /// Namespace of `packaged_with_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        packaged_with_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Admissible model for the `packaged_with` slot.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        packaged_with_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `packaged_with_model_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        packaged_with_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `packaged_with_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        packaged_with_model_organization_id: ::rosetta_uuid::Uuid,
        /// Required role of the `packaged_with` slot.
        #[table_model(generated)]
        packaged_with_slot_role_id: String,
        /// Namespace of `sample_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        sample_slot_namespace_id: ::rosetta_uuid::Uuid,
        /// Slot declaring the `sample` assets.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        sample_slot_id: ::rosetta_uuid::Uuid,
        /// Namespace of `sample_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        sample_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Admissible model for the `sample` slot.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        sample_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `sample_model_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        sample_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by `sample_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        sample_model_organization_id: ::rosetta_uuid::Uuid,
        /// Required role of the `sample` slot.
        #[table_model(generated)]
        sample_slot_role_id: String,
        /// Archive state inherited from this resource.
        #[same_as(aps_procedure_templates::procedure_templates::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by `packaged_with_model_id`.
        #[table_model(database_default)]
        #[infallible]
        packaged_with_model_archived: bool,
        /// Archive state of the row named by `sample_model_id`.
        #[table_model(database_default)]
        #[infallible]
        sample_model_archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        packaging_procedure_templates::namespace_id,
        packaging_procedure_templates::id,
        packaging_procedure_templates::organization_namespace_id,
        packaging_procedure_templates::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        packaging_procedure_templates::namespace_id,
        packaging_procedure_templates::id,
        packaging_procedure_templates::archived,
        packaging_procedure_templates::organization_namespace_id,
        packaging_procedure_templates::organization_id
    );
    impl ::diesel_builders::GetColumn<aps_procedure_templates::procedure_templates::namespace_id>
        for PackagingProcedureTemplate
    {
        fn get_column_ref(
            &self,
        ) -> &<packaging_procedure_templates::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedure_templates::procedure_templates::id>
        for PackagingProcedureTemplate
    {
        fn get_column_ref(
            &self,
        ) -> &<packaging_procedure_templates::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id>
        for PackagingProcedureTemplate
    {
        fn get_column_ref(
            &self,
        ) -> &<packaging_procedure_templates::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for PackagingProcedureTemplate {
        fn get_column_ref(
            &self,
        ) -> &<packaging_procedure_templates::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl PackagingProcedureTemplate {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> PackagingProcedureTemplateKey {
            PackagingProcedureTemplateKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `packaging_procedure_templates`.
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
    pub struct PackagingProcedureTemplateKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `packaging_procedure_templates` row from one
    /// key on its builder.
    pub trait SetPackagingProcedureTemplateKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: PackagingProcedureTemplateKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: PackagingProcedureTemplateKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetPackagingProcedureTemplateKey for T
    where
        T: ::diesel::associations::HasTable<Table = packaging_procedure_templates::table>
            + ::diesel_builders::SetColumn<packaging_procedure_templates::namespace_id>
            + ::diesel_builders::SetColumn<packaging_procedure_templates::id>
            + ::diesel_builders::SetColumn<
                ::aps_procedure_templates::procedure_templates::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_procedure_templates::procedure_templates::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: PackagingProcedureTemplateKey) -> &mut Self {
            ::diesel_builders::SetColumn::<packaging_procedure_templates::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<packaging_procedure_templates::id>::set_column(
                self, key.id,
            );
            ::diesel_builders::SetColumn::<
                ::aps_procedure_templates::procedure_templates::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                ::aps_procedure_templates::procedure_templates::id,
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
    impl From<PackagingProcedureTemplateKey> for ::aps_procedure_templates::ProcedureTemplateKey {
        #[inline]
        fn from(key: PackagingProcedureTemplateKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<PackagingProcedureTemplateKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: PackagingProcedureTemplateKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<PackagingProcedureTemplateKey>
        for (packaging_procedure_templates::namespace_id, packaging_procedure_templates::id)
    {
        type Output = <(
            packaging_procedure_templates::namespace_id,
            packaging_procedure_templates::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: PackagingProcedureTemplateKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Shape of `packaging_procedure_templates` the procedure runner renders.
    pub const PACKAGING_PROCEDURE_TEMPLATES_SHAPE: procedure_like::shape::TemplateShape =
        procedure_like::shape::TemplateShape {
            table_name: "packaging_procedure_templates",
            setpoints: &[],
            slots: &[
                procedure_like::shape::SlotShape {
                    name: "packaged_with",
                    role: procedure_like::shape::SlotRole::Input,
                    model_table_name: "packaging_models",
                    slot_column: "packaged_with_slot_id",
                    model_column: "packaged_with_model_id",
                    placed_into: None,
                    retrieved_from: None,
                },
                procedure_like::shape::SlotShape {
                    name: "sample",
                    role: procedure_like::shape::SlotRole::Input,
                    model_table_name: "sample_models",
                    slot_column: "sample_slot_id",
                    model_column: "sample_model_id",
                    placed_into: None,
                    retrieved_from: None,
                },
            ],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        packaging_procedure_templates,
        ::aps_packaging_models::packaging_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        packaging_procedure_templates,
        ::aps_slot_roles::procedure_template_slots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        packaging_procedure_templates,
        ::aps_procedure_templates::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        packaging_procedure_templates,
        ::aps_resources::resources
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        packaging_procedure_templates,
        ::aps_sample_source_models::sample_models
    );
}
pub use packaging_procedure_templates_model::*;
pub mod packaging_procedures_model {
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
    /// Recorded execution of a packaging template.
    #[table_model(ancestors(aps_resources::resources, aps_procedure_statuses::procedures))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_procedure_statuses::procedures::namespace_id,
                ::aps_procedure_statuses::procedures::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                packaging_procedure_template_namespace_id,
                packaging_procedure_template_id,
                packaging_procedure_template_organization_namespace_id,
                packaging_procedure_template_organization_id
            ),
            (
                ::aps_packaging_models::packaging_procedure_templates::namespace_id,
                ::aps_packaging_models::packaging_procedure_templates::id,
                ::aps_packaging_models::packaging_procedure_templates::organization_namespace_id,
                ::aps_packaging_models::packaging_procedure_templates::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                packaging_procedure_template_namespace_id,
                packaging_procedure_template_id,
                packaging_procedure_template_archived,
                packaging_procedure_template_organization_namespace_id,
                packaging_procedure_template_organization_id
            ),
            (
                ::aps_packaging_models::packaging_procedure_templates::namespace_id,
                ::aps_packaging_models::packaging_procedure_templates::id,
                ::aps_packaging_models::packaging_procedure_templates::archived,
                ::aps_packaging_models::packaging_procedure_templates::organization_namespace_id,
                ::aps_packaging_models::packaging_procedure_templates::organization_id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = packaging_procedures)]
    pub struct PackagingProcedure {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identity shared with the parent procedure.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[same_as(aps_procedure_statuses::procedures::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing the parent resource.
        #[same_as(aps_procedure_statuses::procedures::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `packaging_procedure_template_id`.
        #[same_as(aps_procedure_statuses::procedures::procedure_template_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        packaging_procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Typed template executed by this procedure.
        #[same_as(aps_procedure_statuses::procedures::procedure_template_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        packaging_procedure_template_id: ::rosetta_uuid::Uuid,
        /// Namespace of `packaging_procedure_template_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        packaging_procedure_template_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `packaging_procedure_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        packaging_procedure_template_organization_id: ::rosetta_uuid::Uuid,
        /// Execution status copied from the parent procedure.
        #[same_as(aps_procedure_statuses::procedures::status_id)]
        #[table_model(database_default)]
        #[infallible]
        status_id: String,
        /// Archive state inherited from this resource.
        #[same_as(aps_procedure_statuses::procedures::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by `packaging_procedure_template_id`.
        #[table_model(database_default)]
        #[infallible]
        packaging_procedure_template_archived: bool,
    }
    impl ::diesel_builders::GetColumn<aps_procedure_statuses::procedures::namespace_id>
        for PackagingProcedure
    {
        fn get_column_ref(
            &self,
        ) -> &<packaging_procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedure_statuses::procedures::id> for PackagingProcedure {
        fn get_column_ref(
            &self,
        ) -> &<packaging_procedures::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id> for PackagingProcedure {
        fn get_column_ref(
            &self,
        ) -> &<packaging_procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for PackagingProcedure {
        fn get_column_ref(
            &self,
        ) -> &<packaging_procedures::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl PackagingProcedure {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> PackagingProcedureKey {
            PackagingProcedureKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `packaging_procedures`.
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
    pub struct PackagingProcedureKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `packaging_procedures` row from one key on its
    /// builder.
    pub trait SetPackagingProcedureKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: PackagingProcedureKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: PackagingProcedureKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetPackagingProcedureKey for T
    where
        T: ::diesel::associations::HasTable<Table = packaging_procedures::table>
            + ::diesel_builders::SetColumn<packaging_procedures::namespace_id>
            + ::diesel_builders::SetColumn<packaging_procedures::id>
            + ::diesel_builders::SetColumn<::aps_procedure_statuses::procedures::namespace_id>
            + ::diesel_builders::SetColumn<::aps_procedure_statuses::procedures::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: PackagingProcedureKey) -> &mut Self {
            ::diesel_builders::SetColumn::<packaging_procedures::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<packaging_procedures::id>::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_procedure_statuses::procedures::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<::aps_procedure_statuses::procedures::id>::set_column(
                self, key.id,
            );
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
    impl From<PackagingProcedureKey> for ::aps_procedure_statuses::ProcedureKey {
        #[inline]
        fn from(key: PackagingProcedureKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<PackagingProcedureKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: PackagingProcedureKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<PackagingProcedureKey>
        for (packaging_procedures::namespace_id, packaging_procedures::id)
    {
        type Output = <(
            packaging_procedures::namespace_id,
            packaging_procedures::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: PackagingProcedureKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    impl procedure_like::ProcedureTableLike for packaging_procedures::table {
        type ProcedureTemplateTable = aps_packaging_models::packaging_procedure_templates::table;
    }
    /// Shape of `packaging_procedures` the procedure runner renders.
    pub const PACKAGING_PROCEDURES_SHAPE: procedure_like::shape::ProcedureShape =
        procedure_like::shape::ProcedureShape {
            table_name: "packaging_procedures",
            template_table_name: "packaging_procedure_templates",
            measurements: &[],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        packaging_procedures,
        ::aps_packaging_models::packaging_procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        packaging_procedures,
        ::aps_procedure_statuses::procedures
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        packaging_procedures,
        ::aps_resources::resources
    );
}
pub use packaging_procedures_model::*;
