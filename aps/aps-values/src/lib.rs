#![allow(ambiguous_glob_reexports, reason = "TableModel trait names can collide across tables")]
extern crate self as aps_values;
pub mod asset_collection_elements_model {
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
    /// An asset of a collection value at a position.
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (
                organization_namespace_id,
                organization_id,
                collection_resource_namespace_id,
                collection_resource_id
            ),
            (
                ::aps_resources::resources::organization_namespace_id,
                ::aps_resources::resources::organization_id,
                ::aps_resources::resources::namespace_id,
                ::aps_resources::resources::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                collection_resource_namespace_id,
                collection_resource_id,
                collection_namespace_id,
                collection_id,
                storage_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_values::values::resource_namespace_id,
                ::aps_values::values::resource_id,
                ::aps_values::values::namespace_id,
                ::aps_values::values::id,
                ::aps_values::values::storage_id,
                ::aps_values::values::organization_namespace_id,
                ::aps_values::values::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (asset_namespace_id, asset_id),
            (::aps_assets::assets::namespace_id, ::aps_assets::assets::id)
        )
    )]
    #[diesel(table_name = asset_collection_elements)]
    pub struct AssetCollectionElement {
        /// Namespace this row's identifier lives in.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the element.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the resource that owns the collection.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `collection_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        collection_namespace_id: ::rosetta_uuid::Uuid,
        /// Collection value holding the asset.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        collection_id: ::rosetta_uuid::Uuid,
        /// Namespace of `collection_resource_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        collection_resource_namespace_id: ::rosetta_uuid::Uuid,
        /// Resource owning the collection.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        collection_resource_id: ::rosetta_uuid::Uuid,
        /// Constant `asset_collection`, the storage of the collection.
        #[table_model(generated)]
        #[diesel(sql_type = ::aps_public_value_storage::sql_types::ValueStorage)]
        storage_id: ::aps_public_value_storage::ValueStorage,
        /// Place of the asset in the collection.
        position: i32,
        /// Namespace of `asset_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        asset_namespace_id: ::rosetta_uuid::Uuid,
        /// Asset the collection holds.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        asset_id: ::rosetta_uuid::Uuid,
    }
    ::diesel_builders::prelude::unique_index!(
        asset_collection_elements::collection_namespace_id,
        asset_collection_elements::collection_id,
        asset_collection_elements::collection_resource_namespace_id,
        asset_collection_elements::collection_resource_id,
        asset_collection_elements::asset_namespace_id,
        asset_collection_elements::asset_id,
        asset_collection_elements::organization_namespace_id,
        asset_collection_elements::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        asset_collection_elements::collection_resource_namespace_id,
        asset_collection_elements::collection_resource_id,
        asset_collection_elements::collection_namespace_id,
        asset_collection_elements::collection_id,
        asset_collection_elements::position,
        asset_collection_elements::organization_namespace_id,
        asset_collection_elements::organization_id
    );
    impl AssetCollectionElement {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> AssetCollectionElementKey {
            AssetCollectionElementKey { namespace_id: self.namespace_id, id: self.id }
        }
        /// Returns the key of the `assets` row that foreign key
        /// `asset_collection_elements (asset_namespace_id, asset_id) REFERENCES
        /// assets (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn asset_key(&self) -> ::aps_assets::AssetKey {
            ::aps_assets::AssetKey { namespace_id: self.asset_namespace_id, id: self.asset_id }
        }
    }
    /// The primary key of a row of `asset_collection_elements`.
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
    pub struct AssetCollectionElementKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `asset_collection_elements` row from one key
    /// on its builder.
    pub trait SetAssetCollectionElementKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: AssetCollectionElementKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: AssetCollectionElementKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetAssetCollectionElementKey for T
    where
        T: ::diesel::associations::HasTable<Table = asset_collection_elements::table>
            + ::diesel_builders::SetColumn<asset_collection_elements::namespace_id>
            + ::diesel_builders::SetColumn<asset_collection_elements::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: AssetCollectionElementKey) -> &mut Self {
            ::diesel_builders::SetColumn::<asset_collection_elements::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<asset_collection_elements::id>::set_column(self, key.id);
            self
        }
    }
    impl ::diesel::expression_methods::EqAll<AssetCollectionElementKey>
        for (asset_collection_elements::namespace_id, asset_collection_elements::id)
    {
        type Output = <(
            asset_collection_elements::namespace_id,
            asset_collection_elements::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: AssetCollectionElementKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Sets the `asset_namespace_id, asset_id` columns of a
    /// `asset_collection_elements` row from one key on its builder.
    pub trait SetAssetCollectionElementAssetKey: Sized {
        /// Sets `asset_namespace_id`, `asset_id` from `key`.
        fn asset_key_ref(&mut self, key: ::aps_assets::AssetKey) -> &mut Self;
        /// Sets `asset_namespace_id`, `asset_id` from `key`.
        #[inline]
        #[must_use]
        fn asset_key(mut self, key: ::aps_assets::AssetKey) -> Self {
            self.asset_key_ref(key);
            self
        }
    }
    impl<T> SetAssetCollectionElementAssetKey for T
    where
        T: ::diesel_builders::SetColumn<asset_collection_elements::asset_namespace_id>
            + ::diesel_builders::SetColumn<asset_collection_elements::asset_id>,
    {
        #[inline]
        fn asset_key_ref(&mut self, key: ::aps_assets::AssetKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                asset_collection_elements::asset_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<asset_collection_elements::asset_id>::set_column(
                self, key.id,
            );
            self
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        asset_collection_elements,
        ::aps_assets::assets
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        asset_collection_elements,
        ::aps_resources::resources
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        asset_collection_elements,
        ::aps_values::values
    );
}
pub use asset_collection_elements_model::*;
pub mod asset_value_inheritances_model {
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
    /// An asset value taking its asset from an asset value of another frame.
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (
                organization_namespace_id,
                organization_id,
                resource_namespace_id,
                resource_id
            ),
            (
                ::aps_resources::resources::organization_namespace_id,
                ::aps_resources::resources::organization_id,
                ::aps_resources::resources::namespace_id,
                ::aps_resources::resources::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                resource_namespace_id,
                resource_id,
                value_namespace_id,
                value_id,
                storage_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_values::values::resource_namespace_id,
                ::aps_values::values::resource_id,
                ::aps_values::values::namespace_id,
                ::aps_values::values::id,
                ::aps_values::values::storage_id,
                ::aps_values::values::organization_namespace_id,
                ::aps_values::values::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                parent_resource_namespace_id,
                parent_resource_id,
                parent_value_namespace_id,
                parent_value_id,
                parent_storage_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_values::values::resource_namespace_id,
                ::aps_values::values::resource_id,
                ::aps_values::values::namespace_id,
                ::aps_values::values::id,
                ::aps_values::values::storage_id,
                ::aps_values::values::organization_namespace_id,
                ::aps_values::values::organization_id
            )
        )
    )]
    #[diesel(table_name = asset_value_inheritances)]
    pub struct AssetValueInheritance {
        /// Namespace this row's identifier lives in.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the inheritance.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the resource that owns the inheriting
        /// value.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Constant `asset`, the storage of `value_id`.
        #[table_model(generated)]
        #[diesel(sql_type = ::aps_public_value_storage::sql_types::ValueStorage)]
        storage_id: ::aps_public_value_storage::ValueStorage,
        /// Namespace of `value_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        value_namespace_id: ::rosetta_uuid::Uuid,
        /// Asset value inheriting the asset.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        value_id: ::rosetta_uuid::Uuid,
        /// Namespace of `resource_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        resource_namespace_id: ::rosetta_uuid::Uuid,
        /// Resource owning the inheriting value.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        resource_id: ::rosetta_uuid::Uuid,
        /// Namespace of `parent_value_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_value_namespace_id: ::rosetta_uuid::Uuid,
        /// Asset value the asset is inherited from.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_value_id: ::rosetta_uuid::Uuid,
        /// Namespace of `parent_resource_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_resource_namespace_id: ::rosetta_uuid::Uuid,
        /// Resource owning the inherited value.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_resource_id: ::rosetta_uuid::Uuid,
        /// Constant `asset`, the storage of `parent_value_id`.
        #[table_model(generated)]
        #[diesel(sql_type = ::aps_public_value_storage::sql_types::ValueStorage)]
        parent_storage_id: ::aps_public_value_storage::ValueStorage,
    }
    ::diesel_builders::prelude::unique_index!(
        asset_value_inheritances::resource_namespace_id,
        asset_value_inheritances::resource_id,
        asset_value_inheritances::value_namespace_id,
        asset_value_inheritances::value_id,
        asset_value_inheritances::organization_namespace_id,
        asset_value_inheritances::organization_id
    );
    impl AssetValueInheritance {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> AssetValueInheritanceKey {
            AssetValueInheritanceKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `asset_value_inheritances`.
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
    pub struct AssetValueInheritanceKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `asset_value_inheritances` row from one key on
    /// its builder.
    pub trait SetAssetValueInheritanceKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: AssetValueInheritanceKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: AssetValueInheritanceKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetAssetValueInheritanceKey for T
    where
        T: ::diesel::associations::HasTable<Table = asset_value_inheritances::table>
            + ::diesel_builders::SetColumn<asset_value_inheritances::namespace_id>
            + ::diesel_builders::SetColumn<asset_value_inheritances::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: AssetValueInheritanceKey) -> &mut Self {
            ::diesel_builders::SetColumn::<asset_value_inheritances::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<asset_value_inheritances::id>::set_column(self, key.id);
            self
        }
    }
    impl ::diesel::expression_methods::EqAll<AssetValueInheritanceKey>
        for (asset_value_inheritances::namespace_id, asset_value_inheritances::id)
    {
        type Output = <(
            asset_value_inheritances::namespace_id,
            asset_value_inheritances::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: AssetValueInheritanceKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        asset_value_inheritances,
        ::aps_resources::resources
    );
    ::diesel::allow_tables_to_appear_in_same_query!(asset_value_inheritances, ::aps_values::values);
}
pub use asset_value_inheritances_model::*;
pub mod procedure_load_samples_model {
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
    /// A sample of a load a child run takes from the batch of its parent, at
    /// the pass of the step for that sample.
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (
                organization_namespace_id,
                organization_id,
                load_resource_namespace_id,
                load_resource_id
            ),
            (
                ::aps_resources::resources::organization_namespace_id,
                ::aps_resources::resources::organization_id,
                ::aps_resources::resources::namespace_id,
                ::aps_resources::resources::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                load_namespace_id,
                load_id,
                load_resource_namespace_id,
                load_resource_id,
                asset_namespace_id,
                asset_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_values::asset_collection_elements::collection_namespace_id,
                ::aps_values::asset_collection_elements::collection_id,
                ::aps_values::asset_collection_elements::collection_resource_namespace_id,
                ::aps_values::asset_collection_elements::collection_resource_id,
                ::aps_values::asset_collection_elements::asset_namespace_id,
                ::aps_values::asset_collection_elements::asset_id,
                ::aps_values::asset_collection_elements::organization_namespace_id,
                ::aps_values::asset_collection_elements::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                batch_namespace_id,
                batch_id,
                batch_resource_namespace_id,
                batch_resource_id,
                asset_namespace_id,
                asset_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_values::asset_collection_elements::collection_namespace_id,
                ::aps_values::asset_collection_elements::collection_id,
                ::aps_values::asset_collection_elements::collection_resource_namespace_id,
                ::aps_values::asset_collection_elements::collection_resource_id,
                ::aps_values::asset_collection_elements::asset_namespace_id,
                ::aps_values::asset_collection_elements::asset_id,
                ::aps_values::asset_collection_elements::organization_namespace_id,
                ::aps_values::asset_collection_elements::organization_id
            )
        )
    )]
    #[diesel(table_name = procedure_load_samples)]
    pub struct ProcedureLoadSample {
        /// Namespace this row's identifier lives in.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the sample of the load.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the runs.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `load_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        load_namespace_id: ::rosetta_uuid::Uuid,
        /// Collection value of the child run holding the load.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        load_id: ::rosetta_uuid::Uuid,
        /// Namespace of `load_resource_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        load_resource_namespace_id: ::rosetta_uuid::Uuid,
        /// Child run owning the load.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        load_resource_id: ::rosetta_uuid::Uuid,
        /// Namespace of `asset_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        asset_namespace_id: ::rosetta_uuid::Uuid,
        /// Sample in the load.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        asset_id: ::rosetta_uuid::Uuid,
        /// Namespace of `batch_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        batch_namespace_id: ::rosetta_uuid::Uuid,
        /// Collection value of the parent run the sample is taken from.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        batch_id: ::rosetta_uuid::Uuid,
        /// Namespace of `batch_resource_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        batch_resource_namespace_id: ::rosetta_uuid::Uuid,
        /// Parent run owning the batch.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        batch_resource_id: ::rosetta_uuid::Uuid,
        /// Pass of the step for the sample.
        #[table_model(database_default)]
        iteration: i64,
    }
    ::diesel_builders::prelude::unique_index!(
        procedure_load_samples::load_namespace_id,
        procedure_load_samples::load_id,
        procedure_load_samples::load_resource_namespace_id,
        procedure_load_samples::load_resource_id,
        procedure_load_samples::asset_namespace_id,
        procedure_load_samples::asset_id,
        procedure_load_samples::organization_namespace_id,
        procedure_load_samples::organization_id
    );
    impl ProcedureLoadSample {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureLoadSampleKey {
            ProcedureLoadSampleKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `procedure_load_samples`.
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
    pub struct ProcedureLoadSampleKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_load_samples` row from one key on
    /// its builder.
    pub trait SetProcedureLoadSampleKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureLoadSampleKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureLoadSampleKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureLoadSampleKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_load_samples::table>
            + ::diesel_builders::SetColumn<procedure_load_samples::namespace_id>
            + ::diesel_builders::SetColumn<procedure_load_samples::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureLoadSampleKey) -> &mut Self {
            ::diesel_builders::SetColumn::<procedure_load_samples::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<procedure_load_samples::id>::set_column(self, key.id);
            self
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureLoadSampleKey>
        for (procedure_load_samples::namespace_id, procedure_load_samples::id)
    {
        type Output = <(
            procedure_load_samples::namespace_id,
            procedure_load_samples::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureLoadSampleKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_load_samples,
        ::aps_values::asset_collection_elements
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_load_samples,
        ::aps_resources::resources
    );
}
pub use procedure_load_samples_model::*;
pub mod procedure_template_argument_values_model {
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
    /// A fixed value a step passes to an input of one of its alternatives.
    #[table_model(ancestors(aps_values::values))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(parent_template_namespace_id, parent_template_id, namespace_id, id))]
    #[table_model(
        foreign_key(
            (
                parent_template_namespace_id,
                parent_template_id,
                root_kind,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_templates::procedure_templates::namespace_id,
                ::aps_procedure_templates::procedure_templates::id,
                ::aps_procedure_templates::procedure_templates::kind,
                ::aps_procedure_templates::procedure_templates::organization_namespace_id,
                ::aps_procedure_templates::procedure_templates::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                step_namespace_id,
                step_id,
                parent_template_namespace_id,
                parent_template_id,
                child_template_namespace_id,
                child_template_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_asset_model_ancestors::procedure_template_step_alternatives::step_namespace_id,
                ::aps_asset_model_ancestors::procedure_template_step_alternatives::step_id,
                ::aps_asset_model_ancestors::procedure_template_step_alternatives::parent_template_namespace_id,
                ::aps_asset_model_ancestors::procedure_template_step_alternatives::parent_template_id,
                ::aps_asset_model_ancestors::procedure_template_step_alternatives::child_template_namespace_id,
                ::aps_asset_model_ancestors::procedure_template_step_alternatives::child_template_id,
                ::aps_asset_model_ancestors::procedure_template_step_alternatives::organization_namespace_id,
                ::aps_asset_model_ancestors::procedure_template_step_alternatives::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                child_template_namespace_id,
                child_template_id,
                child_variable_namespace_id,
                child_variable_id
            ),
            (
                ::aps_value_declarations::value_declarations::owner_namespace_id,
                ::aps_value_declarations::value_declarations::owner_id,
                ::aps_value_declarations::value_declarations::namespace_id,
                ::aps_value_declarations::value_declarations::id
            )
        )
    )]
    #[table_model(default(
        aps_values::values::table_name_id,
        ::aps_public_table_kind::TableKind::ProcedureTemplateArgumentValues
    ))]
    #[diesel(table_name = procedure_template_argument_values)]
    pub struct ProcedureTemplateArgumentValue {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the value this row specialises.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Constant `procedure_template_argument_values`, the table of this
        /// row.
        #[table_model(generated)]
        #[diesel(sql_type = ::aps_public_table_kind::sql_types::TableKind)]
        table_name_id: ::aps_public_table_kind::TableKind,
        /// Archive state copied from the value this row specialises.
        #[same_as(aps_values::values::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Namespace of `organization_id`.
        #[same_as(aps_values::values::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the template of the step.
        #[same_as(aps_values::values::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `parent_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Template of the step, which owns the value.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_template_id: ::rosetta_uuid::Uuid,
        /// Resource kind of the template copy holding this row, `ownable` for a
        /// live template.
        #[table_model(database_default)]
        #[infallible]
        #[diesel(sql_type = ::aps_authz_resource_kind::sql_types::ResourceKind)]
        root_kind: ::aps_authz_resource_kind::ResourceKind,
        /// Namespace of `step_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        step_namespace_id: ::rosetta_uuid::Uuid,
        /// Step passing the value.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        step_id: ::rosetta_uuid::Uuid,
        /// Namespace of `child_template_id`.
        #[same_as(aps_values::values::declaration_owner_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Alternative of the step receiving the value.
        #[same_as(aps_values::values::declaration_owner_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_template_id: ::rosetta_uuid::Uuid,
        /// Namespace of `child_variable_id`.
        #[same_as(aps_values::values::declaration_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_variable_namespace_id: ::rosetta_uuid::Uuid,
        /// Input of the alternative receiving the value.
        #[same_as(aps_values::values::declaration_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        child_variable_id: ::rosetta_uuid::Uuid,
    }
    ::diesel_builders::prelude::unique_index!(
        procedure_template_argument_values::step_namespace_id,
        procedure_template_argument_values::step_id,
        procedure_template_argument_values::child_template_namespace_id,
        procedure_template_argument_values::child_template_id,
        procedure_template_argument_values::child_variable_namespace_id,
        procedure_template_argument_values::child_variable_id,
        procedure_template_argument_values::parent_template_namespace_id,
        procedure_template_argument_values::parent_template_id,
        procedure_template_argument_values::organization_namespace_id,
        procedure_template_argument_values::organization_id
    );
    impl ::diesel_builders::GetColumn<aps_values::values::resource_namespace_id>
        for ProcedureTemplateArgumentValue
    {
        fn get_column_ref(
            &self,
        ) -> &<procedure_template_argument_values::parent_template_namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.parent_template_namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_values::values::resource_id>
        for ProcedureTemplateArgumentValue
    {
        fn get_column_ref(
            &self,
        ) -> &<procedure_template_argument_values::parent_template_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.parent_template_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_values::values::namespace_id>
        for ProcedureTemplateArgumentValue
    {
        fn get_column_ref(
            &self,
        ) -> &<procedure_template_argument_values::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_values::values::id> for ProcedureTemplateArgumentValue {
        fn get_column_ref(
            &self,
        ) -> &<procedure_template_argument_values::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ProcedureTemplateArgumentValue {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ProcedureTemplateArgumentValueKey {
            ProcedureTemplateArgumentValueKey {
                parent_template_namespace_id: self.parent_template_namespace_id,
                parent_template_id: self.parent_template_id,
                namespace_id: self.namespace_id,
                id: self.id,
            }
        }
        /// Returns the key of the `value_declarations` row that foreign key
        /// `procedure_template_argument_values (child_template_namespace_id,
        /// child_template_id, child_variable_namespace_id, child_variable_id)
        /// REFERENCES value_declarations (owner_namespace_id, owner_id,
        /// namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn child_variable_key(&self) -> ::aps_value_declarations::ValueDeclarationKey {
            ::aps_value_declarations::ValueDeclarationKey {
                owner_namespace_id: self.child_template_namespace_id,
                owner_id: self.child_template_id,
                namespace_id: self.child_variable_namespace_id,
                id: self.child_variable_id,
            }
        }
    }
    /// The primary key of a row of `procedure_template_argument_values`.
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
    pub struct ProcedureTemplateArgumentValueKey {
        /// The `parent_template_namespace_id` column of the key.
        pub parent_template_namespace_id: ::rosetta_uuid::Uuid,
        /// The `parent_template_id` column of the key.
        pub parent_template_id: ::rosetta_uuid::Uuid,
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `procedure_template_argument_values` row from
    /// one key on its builder.
    pub trait SetProcedureTemplateArgumentValueKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ProcedureTemplateArgumentValueKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ProcedureTemplateArgumentValueKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetProcedureTemplateArgumentValueKey for T
    where
        T: ::diesel::associations::HasTable<Table = procedure_template_argument_values::table>
            + ::diesel_builders::SetColumn<
                procedure_template_argument_values::parent_template_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_template_argument_values::parent_template_id>
            + ::diesel_builders::SetColumn<procedure_template_argument_values::namespace_id>
            + ::diesel_builders::SetColumn<procedure_template_argument_values::id>
            + ::diesel_builders::SetColumn<::aps_values::values::resource_namespace_id>
            + ::diesel_builders::SetColumn<::aps_values::values::resource_id>
            + ::diesel_builders::SetColumn<::aps_values::values::namespace_id>
            + ::diesel_builders::SetColumn<::aps_values::values::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ProcedureTemplateArgumentValueKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_template_argument_values::parent_template_namespace_id,
            >::set_column(self, key.parent_template_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_argument_values::parent_template_id,
            >::set_column(self, key.parent_template_id);
            ::diesel_builders::SetColumn::<
                procedure_template_argument_values::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<procedure_template_argument_values::id>::set_column(
                self, key.id,
            );
            ::diesel_builders::SetColumn::<::aps_values::values::resource_namespace_id>::set_column(
                self,
                key.parent_template_namespace_id,
            );
            ::diesel_builders::SetColumn::<::aps_values::values::resource_id>::set_column(
                self,
                key.parent_template_id,
            );
            ::diesel_builders::SetColumn::<::aps_values::values::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<::aps_values::values::id>::set_column(self, key.id);
            self
        }
    }
    impl From<ProcedureTemplateArgumentValueKey> for ::aps_values::ValueKey {
        #[inline]
        fn from(key: ProcedureTemplateArgumentValueKey) -> Self {
            Self {
                resource_namespace_id: key.parent_template_namespace_id,
                resource_id: key.parent_template_id,
                namespace_id: key.namespace_id,
                id: key.id,
            }
        }
    }
    impl ::diesel::expression_methods::EqAll<ProcedureTemplateArgumentValueKey>
        for (
            procedure_template_argument_values::parent_template_namespace_id,
            procedure_template_argument_values::parent_template_id,
            procedure_template_argument_values::namespace_id,
            procedure_template_argument_values::id,
        )
    {
        type Output = <(
            procedure_template_argument_values::parent_template_namespace_id,
            procedure_template_argument_values::parent_template_id,
            procedure_template_argument_values::namespace_id,
            procedure_template_argument_values::id,
        ) as ::diesel::expression_methods::EqAll<(
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
        )>>::Output;
        #[inline]
        fn eq_all(self, key: ProcedureTemplateArgumentValueKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(
                self,
                (
                    key.parent_template_namespace_id,
                    key.parent_template_id,
                    key.namespace_id,
                    key.id,
                ),
            )
        }
    }
    /// Sets the `child_template_namespace_id, child_template_id,
    /// child_variable_namespace_id, child_variable_id` columns of a
    /// `procedure_template_argument_values` row from one key on its builder.
    pub trait SetProcedureTemplateArgumentValueChildVariableKey: Sized {
        /// Sets `child_template_namespace_id`, `child_template_id`,
        /// `child_variable_namespace_id`, `child_variable_id` from `key`.
        fn child_variable_key_ref(
            &mut self,
            key: ::aps_value_declarations::ValueDeclarationKey,
        ) -> &mut Self;
        /// Sets `child_template_namespace_id`, `child_template_id`,
        /// `child_variable_namespace_id`, `child_variable_id` from `key`.
        #[inline]
        #[must_use]
        fn child_variable_key(
            mut self,
            key: ::aps_value_declarations::ValueDeclarationKey,
        ) -> Self {
            self.child_variable_key_ref(key);
            self
        }
    }
    impl<T> SetProcedureTemplateArgumentValueChildVariableKey for T
    where
        T: ::diesel_builders::SetColumn<
                procedure_template_argument_values::child_template_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_template_argument_values::child_template_id>
            + ::diesel_builders::SetColumn<
                procedure_template_argument_values::child_variable_namespace_id,
            > + ::diesel_builders::SetColumn<procedure_template_argument_values::child_variable_id>,
    {
        #[inline]
        fn child_variable_key_ref(
            &mut self,
            key: ::aps_value_declarations::ValueDeclarationKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<
                procedure_template_argument_values::child_template_namespace_id,
            >::set_column(self, key.owner_namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_argument_values::child_template_id,
            >::set_column(self, key.owner_id);
            ::diesel_builders::SetColumn::<
                procedure_template_argument_values::child_variable_namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<
                procedure_template_argument_values::child_variable_id,
            >::set_column(self, key.id);
            self
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_argument_values,
        ::aps_asset_model_ancestors::procedure_template_step_alternatives
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_argument_values,
        ::aps_procedure_templates::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_argument_values,
        ::aps_value_declarations::value_declarations
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        procedure_template_argument_values,
        ::aps_values::values
    );
}
pub use procedure_template_argument_values_model::*;
pub mod value_deviations_model {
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
    /// Why a value outside a strict range of its declaration is kept.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (
                organization_namespace_id,
                organization_id,
                resource_namespace_id,
                resource_id
            ),
            (
                ::aps_resources::resources::organization_namespace_id,
                ::aps_resources::resources::organization_id,
                ::aps_resources::resources::namespace_id,
                ::aps_resources::resources::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (resource_namespace_id, resource_id, value_namespace_id, value_id),
            (
                ::aps_values::values::resource_namespace_id,
                ::aps_values::values::resource_id,
                ::aps_values::values::namespace_id,
                ::aps_values::values::id
            )
        )
    )]
    #[diesel(table_name = value_deviations)]
    pub struct ValueDeviation {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the deviation.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the resource that owns the value.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `value_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        value_namespace_id: ::rosetta_uuid::Uuid,
        /// Value the deviation keeps.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        value_id: ::rosetta_uuid::Uuid,
        /// Namespace of `resource_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        resource_namespace_id: ::rosetta_uuid::Uuid,
        /// Resource owning the value.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        resource_id: ::rosetta_uuid::Uuid,
        /// Why the value is kept.
        reason: String,
    }
    ::diesel_builders::prelude::unique_index!(
        value_deviations::resource_namespace_id,
        value_deviations::resource_id,
        value_deviations::value_namespace_id,
        value_deviations::value_id,
        value_deviations::organization_namespace_id,
        value_deviations::organization_id
    );
    impl ::diesel_builders::ValidateColumn<value_deviations::reason>
        for <value_deviations::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(reason: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if reason.is_empty() {
                return Err(::validation_errors::ValidationError::empty(
                    <crate::value_deviations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::value_deviations::reason::NAME,
                ));
            }
            if reason.chars().count() > 8192usize {
                return Err(::validation_errors::ValidationError::exceeds_max_length(
                    <crate::value_deviations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::value_deviations::reason::NAME,
                    8192usize,
                ));
            }
            Ok(())
        }
    }
    impl ValueDeviation {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ValueDeviationKey {
            ValueDeviationKey { namespace_id: self.namespace_id, id: self.id }
        }
        /// Returns the key of the `values` row that foreign key
        /// `value_deviations (resource_namespace_id, resource_id,
        /// value_namespace_id, value_id) REFERENCES values
        /// (resource_namespace_id, resource_id, namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn value_key(&self) -> ::aps_values::ValueKey {
            ::aps_values::ValueKey {
                resource_namespace_id: self.resource_namespace_id,
                resource_id: self.resource_id,
                namespace_id: self.value_namespace_id,
                id: self.value_id,
            }
        }
    }
    /// The primary key of a row of `value_deviations`.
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
    pub struct ValueDeviationKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `value_deviations` row from one key on its
    /// builder.
    pub trait SetValueDeviationKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ValueDeviationKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ValueDeviationKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetValueDeviationKey for T
    where
        T: ::diesel::associations::HasTable<Table = value_deviations::table>
            + ::diesel_builders::SetColumn<value_deviations::namespace_id>
            + ::diesel_builders::SetColumn<value_deviations::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ValueDeviationKey) -> &mut Self {
            ::diesel_builders::SetColumn::<value_deviations::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<value_deviations::id>::set_column(self, key.id);
            self
        }
    }
    impl ::diesel::expression_methods::EqAll<ValueDeviationKey>
        for (value_deviations::namespace_id, value_deviations::id)
    {
        type Output = <(
            value_deviations::namespace_id,
            value_deviations::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: ValueDeviationKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Sets the `resource_namespace_id, resource_id, value_namespace_id,
    /// value_id` columns of a `value_deviations` row from one key on its
    /// builder.
    pub trait SetValueDeviationValueKey: Sized {
        /// Sets `resource_namespace_id`, `resource_id`, `value_namespace_id`,
        /// `value_id` from `key`.
        fn value_key_ref(&mut self, key: ::aps_values::ValueKey) -> &mut Self;
        /// Sets `resource_namespace_id`, `resource_id`, `value_namespace_id`,
        /// `value_id` from `key`.
        #[inline]
        #[must_use]
        fn value_key(mut self, key: ::aps_values::ValueKey) -> Self {
            self.value_key_ref(key);
            self
        }
    }
    impl<T> SetValueDeviationValueKey for T
    where
        T: ::diesel_builders::SetColumn<value_deviations::resource_namespace_id>
            + ::diesel_builders::SetColumn<value_deviations::resource_id>
            + ::diesel_builders::SetColumn<value_deviations::value_namespace_id>
            + ::diesel_builders::SetColumn<value_deviations::value_id>,
    {
        #[inline]
        fn value_key_ref(&mut self, key: ::aps_values::ValueKey) -> &mut Self {
            ::diesel_builders::SetColumn::<value_deviations::resource_namespace_id>::set_column(
                self,
                key.resource_namespace_id,
            );
            ::diesel_builders::SetColumn::<value_deviations::resource_id>::set_column(
                self,
                key.resource_id,
            );
            ::diesel_builders::SetColumn::<value_deviations::value_namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<value_deviations::value_id>::set_column(self, key.id);
            self
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(value_deviations, ::aps_resources::resources);
    ::diesel::allow_tables_to_appear_in_same_query!(value_deviations, ::aps_values::values);
}
pub use value_deviations_model::*;
pub mod values_model {
    #[derive(
        Clone,
        Debug,
        PartialEq,
        ::serde::Serialize,
        ::serde::Deserialize,
        ::diesel::Queryable,
        ::diesel::Selectable,
        ::diesel::Identifiable,
        ::diesel::Associations,
        ::diesel_builders::prelude::TableModel,
    )]
    /// A value of a declaration, owned by a run, a model, an asset or a
    /// template, whose owner row the table of `table_name_id` holds.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(belongs_to(aps_table_names::TableName, foreign_key = table_name_id))]
    #[diesel(primary_key(resource_namespace_id, resource_id, namespace_id, id))]
    #[table_model(
        foreign_key(
            (
                organization_namespace_id,
                organization_id,
                resource_namespace_id,
                resource_id,
                owner_kind,
                archived
            ),
            (
                ::aps_resources::resources::organization_namespace_id,
                ::aps_resources::resources::organization_id,
                ::aps_resources::resources::namespace_id,
                ::aps_resources::resources::id,
                ::aps_resources::resources::kind,
                ::aps_resources::resources::archived
            )
        )
    )]
    #[table_model(foreign_key((table_name_id), (::aps_table_names::table_names::id)))]
    #[table_model(
        foreign_key(
            (
                declaration_owner_namespace_id,
                declaration_owner_id,
                declaration_namespace_id,
                declaration_id,
                value_kind_id,
                storage_id
            ),
            (
                ::aps_value_declarations::value_declarations::owner_namespace_id,
                ::aps_value_declarations::value_declarations::owner_id,
                ::aps_value_declarations::value_declarations::namespace_id,
                ::aps_value_declarations::value_declarations::id,
                ::aps_value_declarations::value_declarations::value_kind_id,
                ::aps_value_declarations::value_declarations::storage_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                declaration_owner_namespace_id,
                declaration_owner_id,
                declaration_namespace_id,
                declaration_id,
                role_id
            ),
            (
                ::aps_value_declarations::value_declarations::owner_namespace_id,
                ::aps_value_declarations::value_declarations::owner_id,
                ::aps_value_declarations::value_declarations::namespace_id,
                ::aps_value_declarations::value_declarations::id,
                ::aps_value_declarations::value_declarations::role_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                declaration_owner_namespace_id,
                declaration_owner_id,
                declaration_namespace_id,
                declaration_id,
                maximum_length
            ),
            (
                ::aps_value_declarations::value_declarations::owner_namespace_id,
                ::aps_value_declarations::value_declarations::owner_id,
                ::aps_value_declarations::value_declarations::namespace_id,
                ::aps_value_declarations::value_declarations::id,
                ::aps_value_declarations::value_declarations::maximum_length
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                declaration_owner_namespace_id,
                declaration_owner_id,
                declaration_namespace_id,
                declaration_id,
                clock_checked
            ),
            (
                ::aps_value_declarations::value_declarations::owner_namespace_id,
                ::aps_value_declarations::value_declarations::owner_id,
                ::aps_value_declarations::value_declarations::namespace_id,
                ::aps_value_declarations::value_declarations::id,
                ::aps_value_declarations::value_declarations::clock_checked
            )
        )
    )]
    #[table_model(
        foreign_key(
            (value_kind_id, storage_id),
            (
                ::aps_value_declarations::value_kinds::id,
                ::aps_value_declarations::value_kinds::storage_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (bound_asset_model_namespace_id, bound_asset_model_id),
            (
                ::aps_asset_models::asset_models::namespace_id,
                ::aps_asset_models::asset_models::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                bound_asset_namespace_id,
                bound_asset_id,
                bound_asset_model_copy_namespace_id,
                bound_asset_model_copy_id
            ),
            (
                ::aps_assets::assets::namespace_id,
                ::aps_assets::assets::id,
                ::aps_assets::assets::model_namespace_id,
                ::aps_assets::assets::model_id
            )
        )
    )]
    #[diesel(table_name = values)]
    pub struct Value {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the value.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the resource that owns the value.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `resource_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        resource_namespace_id: ::rosetta_uuid::Uuid,
        /// Resource owning the value, a run, a model, an asset or a template.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        resource_id: ::rosetta_uuid::Uuid,
        /// Resource kind of the owner, fixed to `'ownable'`.
        #[table_model(database_default)]
        #[diesel(sql_type = ::aps_authz_resource_kind::sql_types::ResourceKind)]
        owner_kind: ::aps_authz_resource_kind::ResourceKind,
        /// Archive state copied from the owning resource.
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Table holding the owner row of the value.
        #[infallible]
        #[diesel(sql_type = ::aps_public_table_kind::sql_types::TableKind)]
        table_name_id: ::aps_public_table_kind::TableKind,
        /// Namespace of `declaration_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        declaration_namespace_id: ::rosetta_uuid::Uuid,
        /// Declaration the value is a value of.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        declaration_id: ::rosetta_uuid::Uuid,
        /// Namespace of `declaration_owner_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        declaration_owner_namespace_id: ::rosetta_uuid::Uuid,
        /// Owner of the declaration, a resource or, for a parameter, a catalog
        /// function.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        declaration_owner_id: ::rosetta_uuid::Uuid,
        /// Kind of the value.
        #[infallible]
        value_kind_id: String,
        /// Storage of `value_kind_id`.
        #[infallible]
        #[diesel(sql_type = ::aps_public_value_storage::sql_types::ValueStorage)]
        storage_id: ::aps_public_value_storage::ValueStorage,
        /// A number.
        float_value: Option<f64>,
        /// An integer.
        #[infallible]
        integer_value: Option<i64>,
        /// A boolean.
        #[infallible]
        boolean_value: Option<bool>,
        /// A text, a choice, a molecular formula or a JSON document.
        text_value: Option<String>,
        /// An instant.
        #[infallible]
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        instant_value: Option<::rosetta_utc::TimestampUTC>,
        /// A point on the Earth.
        #[infallible]
        #[diesel(sql_type = ::sqlitegis::diesel::Geography)]
        point_value: Option<::sqlitegis::diesel::GeographyValue>,
        /// A UUID.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        uuid_value: Option<::rosetta_uuid::Uuid>,
        /// Namespace of `bound_asset_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        bound_asset_model_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Model of an asset value, or the model an `asset_model` value names.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        bound_asset_model_id: Option<::rosetta_uuid::Uuid>,
        /// Namespace of `bound_asset_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        bound_asset_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Asset of an asset value, absent for an asset known by its model.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        bound_asset_id: Option<::rosetta_uuid::Uuid>,
        /// `bound_asset_model_namespace_id` where `bound_asset_id` is present.
        #[table_model(generated)]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        bound_asset_model_copy_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// `bound_asset_model_id` where `bound_asset_id` is present.
        #[table_model(generated)]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        bound_asset_model_copy_id: Option<::rosetta_uuid::Uuid>,
        /// Role of the declaration, copied from it.
        #[infallible]
        role_id: Option<String>,
        /// Greatest number of characters of the declaration, copied from it.
        #[infallible]
        maximum_length: Option<i32>,
        /// Whether the declaration compares an instant with the clock of the
        /// server, copied from it.
        #[infallible]
        clock_checked: Option<bool>,
    }
    ::diesel_builders::prelude::unique_index!(
        values::resource_namespace_id,
        values::resource_id,
        values::namespace_id,
        values::id,
        values::archived
    );
    ::diesel_builders::prelude::unique_index!(
        values::resource_namespace_id,
        values::resource_id,
        values::namespace_id,
        values::id,
        values::table_name_id
    );
    ::diesel_builders::prelude::unique_index!(
        values::resource_namespace_id,
        values::resource_id,
        values::namespace_id,
        values::id,
        values::storage_id
    );
    ::diesel_builders::prelude::unique_index!(
        values::resource_namespace_id,
        values::resource_id,
        values::namespace_id,
        values::id,
        values::organization_namespace_id,
        values::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        values::resource_namespace_id,
        values::resource_id,
        values::namespace_id,
        values::id,
        values::storage_id,
        values::organization_namespace_id,
        values::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        values::resource_namespace_id,
        values::resource_id,
        values::namespace_id,
        values::id,
        values::organization_namespace_id,
        values::organization_id,
        values::declaration_owner_namespace_id,
        values::declaration_owner_id,
        values::declaration_namespace_id,
        values::declaration_id
    );
    impl ::diesel_builders::ValidateColumn<values::owner_kind>
        for <values::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(
            owner_kind: &::aps_authz_resource_kind::ResourceKind,
        ) -> Result<(), Self::Error> {
            use diesel::Column;
            if *owner_kind != ::aps_authz_resource_kind::ResourceKind::Ownable {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::values::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::values::owner_kind::NAME],
                    "owner_kind = 'ownable'::authz.resource_kind",
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<values::float_value>
        for <values::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(float_value: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if ::sql_values::postgres::PgFloat8::from(*float_value)
                <= ::sql_values::postgres::PgFloat8::from(f64::NEG_INFINITY)
            {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::values::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::values::float_value::NAME],
                    "float_value > '-Infinity'::DOUBLE PRECISION",
                ));
            }
            if ::sql_values::postgres::PgFloat8::from(*float_value)
                >= ::sql_values::postgres::PgFloat8::from(f64::INFINITY)
            {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::values::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::values::float_value::NAME],
                    "float_value < 'Infinity'::DOUBLE PRECISION",
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<values::text_value>
        for <values::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(text_value: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if text_value.is_empty() {
                return Err(::validation_errors::ValidationError::empty(
                    <crate::values::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::values::text_value::NAME,
                ));
            }
            if text_value.chars().count() > 65536usize {
                return Err(::validation_errors::ValidationError::exceeds_max_length(
                    <crate::values::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::values::text_value::NAME,
                    65536usize,
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<values::table>
        for <values::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(bound_asset_model_namespace_id), Some(bound_asset_model_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    values::bound_asset_model_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    values::bound_asset_model_id,
                >>::may_get_column_ref(self),
            )
                && (*bound_asset_model_namespace_id).is_none()
                    != (*bound_asset_model_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::values::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::values::bound_asset_model_namespace_id::NAME,
                            crate::values::bound_asset_model_id::NAME,
                        ],
                        "(bound_asset_model_namespace_id IS NULL) = (bound_asset_model_id IS NULL)",
                    ),
                );
            }
            if let (Some(bound_asset_namespace_id), Some(bound_asset_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    values::bound_asset_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    values::bound_asset_id,
                >>::may_get_column_ref(self),
            ) && (*bound_asset_namespace_id).is_none() != (*bound_asset_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::values::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::values::bound_asset_namespace_id::NAME,
                            crate::values::bound_asset_id::NAME,
                        ],
                        "(bound_asset_namespace_id IS NULL) = (bound_asset_id IS NULL)",
                    ),
                );
            }
            if let (
                Some(storage_id),
                Some(float_value),
                Some(integer_value),
                Some(boolean_value),
                Some(text_value),
                Some(instant_value),
                Some(point_value),
                Some(uuid_value),
                Some(bound_asset_model_id),
                Some(bound_asset_id),
            ) = (
                <Self as diesel_builders::MayGetColumn<
                    values::storage_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    values::float_value,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    values::integer_value,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    values::boolean_value,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    values::text_value,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    values::instant_value,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    values::point_value,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    values::uuid_value,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    values::bound_asset_model_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    values::bound_asset_id,
                >>::may_get_column_ref(self),
            ) {
                if (*storage_id == ::aps_public_value_storage::ValueStorage::Float)
                    != (*float_value).is_some()
                {
                    return Err(
                        ::validation_errors::ValidationError::check_violated(
                            <crate::values::table as ::diesel_builders::TableExt>::TABLE_NAME,
                            &[
                                crate::values::storage_id::NAME,
                                crate::values::float_value::NAME,
                            ],
                            "(storage_id = 'float'::value_storage) = (float_value IS NOT NULL)",
                        ),
                    );
                }
                if (*storage_id == ::aps_public_value_storage::ValueStorage::Integer)
                    != (*integer_value).is_some()
                {
                    return Err(
                        ::validation_errors::ValidationError::check_violated(
                            <crate::values::table as ::diesel_builders::TableExt>::TABLE_NAME,
                            &[
                                crate::values::storage_id::NAME,
                                crate::values::integer_value::NAME,
                            ],
                            "(storage_id = 'integer'::value_storage) = (integer_value IS NOT NULL)",
                        ),
                    );
                }
                if (*storage_id == ::aps_public_value_storage::ValueStorage::Boolean)
                    != (*boolean_value).is_some()
                {
                    return Err(
                        ::validation_errors::ValidationError::check_violated(
                            <crate::values::table as ::diesel_builders::TableExt>::TABLE_NAME,
                            &[
                                crate::values::storage_id::NAME,
                                crate::values::boolean_value::NAME,
                            ],
                            "(storage_id = 'boolean'::value_storage) = (boolean_value IS NOT NULL)",
                        ),
                    );
                }
                if (*storage_id == ::aps_public_value_storage::ValueStorage::Text)
                    != text_value.as_deref().is_some()
                {
                    return Err(
                        ::validation_errors::ValidationError::check_violated(
                            <crate::values::table as ::diesel_builders::TableExt>::TABLE_NAME,
                            &[
                                crate::values::storage_id::NAME,
                                crate::values::text_value::NAME,
                            ],
                            "(storage_id = 'text'::value_storage) = (text_value IS NOT NULL)",
                        ),
                    );
                }
                if (*storage_id == ::aps_public_value_storage::ValueStorage::Instant)
                    != (*instant_value).is_some()
                {
                    return Err(
                        ::validation_errors::ValidationError::check_violated(
                            <crate::values::table as ::diesel_builders::TableExt>::TABLE_NAME,
                            &[
                                crate::values::storage_id::NAME,
                                crate::values::instant_value::NAME,
                            ],
                            "(storage_id = 'instant'::value_storage) = (instant_value IS NOT NULL)",
                        ),
                    );
                }
                if (*storage_id == ::aps_public_value_storage::ValueStorage::Point)
                    != point_value.as_ref().is_some()
                {
                    return Err(
                        ::validation_errors::ValidationError::check_violated(
                            <crate::values::table as ::diesel_builders::TableExt>::TABLE_NAME,
                            &[
                                crate::values::storage_id::NAME,
                                crate::values::point_value::NAME,
                            ],
                            "(storage_id = 'point'::value_storage) = (point_value IS NOT NULL)",
                        ),
                    );
                }
                if (*storage_id == ::aps_public_value_storage::ValueStorage::Uuid)
                    != (*uuid_value).is_some()
                {
                    return Err(
                        ::validation_errors::ValidationError::check_violated(
                            <crate::values::table as ::diesel_builders::TableExt>::TABLE_NAME,
                            &[
                                crate::values::storage_id::NAME,
                                crate::values::uuid_value::NAME,
                            ],
                            "(storage_id = 'uuid'::value_storage) = (uuid_value IS NOT NULL)",
                        ),
                    );
                }
                if ((*storage_id == ::aps_public_value_storage::ValueStorage::Asset)
                    || (*storage_id
                        == ::aps_public_value_storage::ValueStorage::AssetModel))
                    != (*bound_asset_model_id).is_some()
                {
                    return Err(
                        ::validation_errors::ValidationError::check_violated(
                            <crate::values::table as ::diesel_builders::TableExt>::TABLE_NAME,
                            &[
                                crate::values::storage_id::NAME,
                                crate::values::bound_asset_model_id::NAME,
                            ],
                            "(storage_id = ANY(ARRAY['asset'::value_storage, 'asset_model'::value_storage])) = (bound_asset_model_id IS NOT NULL)",
                        ),
                    );
                }
                if !((*storage_id == ::aps_public_value_storage::ValueStorage::Asset)
                    || (*bound_asset_id).is_none())
                {
                    return Err(
                        ::validation_errors::ValidationError::check_violated(
                            <crate::values::table as ::diesel_builders::TableExt>::TABLE_NAME,
                            &[
                                crate::values::storage_id::NAME,
                                crate::values::bound_asset_id::NAME,
                            ],
                            "(storage_id = 'asset'::value_storage) OR (bound_asset_id IS NULL)",
                        ),
                    );
                }
            }
            if let (
                Some(table_name_id),
                Some(value_kind_id),
                Some(storage_id),
                Some(role_id),
                Some(maximum_length),
                Some(clock_checked),
            ) = (
                <Self as diesel_builders::MayGetColumn<values::table_name_id>>::may_get_column_ref(
                    self,
                ),
                <Self as diesel_builders::MayGetColumn<values::value_kind_id>>::may_get_column_ref(
                    self,
                ),
                <Self as diesel_builders::MayGetColumn<values::storage_id>>::may_get_column_ref(
                    self,
                ),
                <Self as diesel_builders::MayGetColumn<values::role_id>>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<values::maximum_length>>::may_get_column_ref(
                    self,
                ),
                <Self as diesel_builders::MayGetColumn<values::clock_checked>>::may_get_column_ref(
                    self,
                ),
            ) {
                if (((*storage_id == ::aps_public_value_storage::ValueStorage::Asset)
                    || (*storage_id
                        == ::aps_public_value_storage::ValueStorage::AssetCollection))
                    && ((*table_name_id
                        != ::aps_public_table_kind::TableKind::ProcedureTemplateOriginConditionValues)
                        && (*table_name_id
                            != ::aps_public_table_kind::TableKind::ProcedureTemplateConstraintArgumentValues)))
                    != role_id.as_deref().is_some()
                {
                    return Err(
                        ::validation_errors::ValidationError::check_violated(
                            <crate::values::table as ::diesel_builders::TableExt>::TABLE_NAME,
                            &[
                                crate::values::storage_id::NAME,
                                crate::values::table_name_id::NAME,
                                crate::values::role_id::NAME,
                            ],
                            "((storage_id = ANY(ARRAY['asset'::value_storage, 'asset_collection'::value_storage])) AND (table_name_id <> ALL(ARRAY['procedure_template_origin_condition_values'::table_kind, 'procedure_template_constraint_argument_values'::table_kind]))) = (role_id IS NOT NULL)",
                        ),
                    );
                }
                if ((*storage_id == ::aps_public_value_storage::ValueStorage::Text)
                    && ((value_kind_id.as_str() != "choice")
                        && (value_kind_id.as_str() != "molecular_formula")))
                    != (*maximum_length).is_some()
                {
                    return Err(::validation_errors::ValidationError::check_violated(
                        <crate::values::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::values::storage_id::NAME,
                            crate::values::value_kind_id::NAME,
                            crate::values::maximum_length::NAME,
                        ],
                        "((storage_id = 'text'::value_storage) AND (value_kind_id <> ALL(ARRAY['choice'::TEXT, 'molecular_formula'::TEXT]))) = (maximum_length IS NOT NULL)",
                    ));
                }
                if (value_kind_id.as_str() == "instant") != (*clock_checked).is_some() {
                    return Err(::validation_errors::ValidationError::check_violated(
                        <crate::values::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[crate::values::value_kind_id::NAME, crate::values::clock_checked::NAME],
                        "(value_kind_id = 'instant'::TEXT) = (clock_checked IS NOT NULL)",
                    ));
                }
            }
            if let (Some(text_value), Some(maximum_length)) = (
                <Self as diesel_builders::MayGetColumn<values::text_value>>::may_get_column_ref(
                    self,
                ),
                <Self as diesel_builders::MayGetColumn<values::maximum_length>>::may_get_column_ref(
                    self,
                ),
            ) && text_value
                .as_deref()
                .map(|value| value.chars().count())
                .zip(*maximum_length)
                .map(|(left, right)| i128::try_from(left).unwrap_or(i128::MAX) <= i128::from(right))
                == Some(false)
            {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::values::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::values::text_value::NAME, crate::values::maximum_length::NAME],
                    "length(text_value) <= maximum_length",
                ));
            }
            if let (Some(value_kind_id), Some(text_value)) = (
                <Self as diesel_builders::MayGetColumn<values::value_kind_id>>::may_get_column_ref(
                    self,
                ),
                <Self as diesel_builders::MayGetColumn<values::text_value>>::may_get_column_ref(
                    self,
                ),
            ) && (match (
                Some(value_kind_id.as_str() != "json"),
                text_value
                    .as_deref()
                    .map(|text| ::serde_json::from_str::<::serde::de::IgnoredAny>(text).is_ok()),
            ) {
                (Some(true), _) | (_, Some(true)) => Some(true),
                (Some(_), Some(_)) => Some(!true),
                _ => None,
            }) == Some(false)
            {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::values::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::values::value_kind_id::NAME, crate::values::text_value::NAME],
                    "(value_kind_id <> 'json'::TEXT) OR (text_value IS JSON)",
                ));
            }
            Ok(())
        }
    }
    impl Value {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ValueKey {
            ValueKey {
                resource_namespace_id: self.resource_namespace_id,
                resource_id: self.resource_id,
                namespace_id: self.namespace_id,
                id: self.id,
            }
        }
        /// Returns the key of the `asset_models` row that foreign key `values
        /// (bound_asset_model_namespace_id, bound_asset_model_id) REFERENCES
        /// asset_models (namespace_id, id)` references, or `None` while one of
        /// its columns is null.
        #[inline]
        #[must_use]
        pub fn bound_asset_model_key(&self) -> Option<::aps_asset_models::AssetModelKey> {
            Some(::aps_asset_models::AssetModelKey {
                namespace_id: self.bound_asset_model_namespace_id?,
                id: self.bound_asset_model_id?,
            })
        }
    }
    /// The primary key of a row of `values`.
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
    pub struct ValueKey {
        /// The `resource_namespace_id` column of the key.
        pub resource_namespace_id: ::rosetta_uuid::Uuid,
        /// The `resource_id` column of the key.
        pub resource_id: ::rosetta_uuid::Uuid,
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `values` row from one key on its builder.
    pub trait SetValueKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ValueKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ValueKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetValueKey for T
    where
        T: ::diesel::associations::HasTable<Table = values::table>
            + ::diesel_builders::SetColumn<values::resource_namespace_id>
            + ::diesel_builders::SetColumn<values::resource_id>
            + ::diesel_builders::SetColumn<values::namespace_id>
            + ::diesel_builders::SetColumn<values::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ValueKey) -> &mut Self {
            ::diesel_builders::SetColumn::<values::resource_namespace_id>::set_column(
                self,
                key.resource_namespace_id,
            );
            ::diesel_builders::SetColumn::<values::resource_id>::set_column(self, key.resource_id);
            ::diesel_builders::SetColumn::<values::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<values::id>::set_column(self, key.id);
            self
        }
    }
    impl ::diesel::expression_methods::EqAll<ValueKey>
        for (values::resource_namespace_id, values::resource_id, values::namespace_id, values::id)
    {
        type Output = <(
            values::resource_namespace_id,
            values::resource_id,
            values::namespace_id,
            values::id,
        ) as ::diesel::expression_methods::EqAll<(
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
        )>>::Output;
        #[inline]
        fn eq_all(self, key: ValueKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(
                self,
                (key.resource_namespace_id, key.resource_id, key.namespace_id, key.id),
            )
        }
    }
    /// Sets the `bound_asset_model_namespace_id, bound_asset_model_id` columns
    /// of a `values` row from one key on its builder.
    pub trait SetValueBoundAssetModelKey: Sized {
        /// Sets `bound_asset_model_namespace_id`, `bound_asset_model_id` from
        /// `key`.
        fn bound_asset_model_key_ref(
            &mut self,
            key: ::aps_asset_models::AssetModelKey,
        ) -> &mut Self;
        /// Sets `bound_asset_model_namespace_id`, `bound_asset_model_id` from
        /// `key`.
        #[inline]
        #[must_use]
        fn bound_asset_model_key(mut self, key: ::aps_asset_models::AssetModelKey) -> Self {
            self.bound_asset_model_key_ref(key);
            self
        }
    }
    impl<T> SetValueBoundAssetModelKey for T
    where
        T: ::diesel_builders::SetColumn<values::bound_asset_model_namespace_id>
            + ::diesel_builders::SetColumn<values::bound_asset_model_id>,
    {
        #[inline]
        fn bound_asset_model_key_ref(
            &mut self,
            key: ::aps_asset_models::AssetModelKey,
        ) -> &mut Self {
            ::diesel_builders::SetColumn::<values::bound_asset_model_namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<values::bound_asset_model_id>::set_column(self, key.id);
            self
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(values, ::aps_asset_models::asset_models);
    ::diesel::allow_tables_to_appear_in_same_query!(values, ::aps_assets::assets);
    ::diesel::allow_tables_to_appear_in_same_query!(values, ::aps_resources::resources);
    ::diesel::allow_tables_to_appear_in_same_query!(values, ::aps_table_names::table_names);
    ::diesel::allow_tables_to_appear_in_same_query!(
        values,
        ::aps_value_declarations::value_declarations
    );
    ::diesel::allow_tables_to_appear_in_same_query!(values, ::aps_value_declarations::value_kinds);
}
pub use values_model::*;
