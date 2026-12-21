#![allow(ambiguous_glob_reexports, reason = "TableModel trait names can collide across tables")]
extern crate self as aps_weighing_procedure_templates;
pub mod weighing_procedure_templates_model {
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
    /// Typed slots and parameters for weighing.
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
                weighed_asset_slot_namespace_id,
                weighed_asset_slot_id,
                namespace_id,
                id,
                weighed_asset_model_namespace_id,
                weighed_asset_model_id,
                weighed_asset_slot_role_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_templates::procedure_template_slots::namespace_id,
                ::aps_procedure_templates::procedure_template_slots::id,
                ::aps_procedure_templates::procedure_template_slots::procedure_template_namespace_id,
                ::aps_procedure_templates::procedure_template_slots::procedure_template_id,
                ::aps_procedure_templates::procedure_template_slots::asset_model_namespace_id,
                ::aps_procedure_templates::procedure_template_slots::asset_model_id,
                ::aps_procedure_templates::procedure_template_slots::role_id,
                ::aps_procedure_templates::procedure_template_slots::organization_namespace_id,
                ::aps_procedure_templates::procedure_template_slots::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                weighed_asset_model_namespace_id,
                weighed_asset_model_id,
                weighed_asset_model_organization_namespace_id,
                weighed_asset_model_organization_id
            ),
            (
                ::aps_resources::physical_asset_models::namespace_id,
                ::aps_resources::physical_asset_models::id,
                ::aps_resources::physical_asset_models::organization_namespace_id,
                ::aps_resources::physical_asset_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                weighed_asset_model_namespace_id,
                weighed_asset_model_id,
                weighed_asset_model_archived,
                weighed_asset_model_organization_namespace_id,
                weighed_asset_model_organization_id
            ),
            (
                ::aps_resources::physical_asset_models::namespace_id,
                ::aps_resources::physical_asset_models::id,
                ::aps_resources::physical_asset_models::archived,
                ::aps_resources::physical_asset_models::organization_namespace_id,
                ::aps_resources::physical_asset_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                weighed_with_slot_namespace_id,
                weighed_with_slot_id,
                namespace_id,
                id,
                weighed_with_model_namespace_id,
                weighed_with_model_id,
                weighed_with_slot_role_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_procedure_templates::procedure_template_slots::namespace_id,
                ::aps_procedure_templates::procedure_template_slots::id,
                ::aps_procedure_templates::procedure_template_slots::procedure_template_namespace_id,
                ::aps_procedure_templates::procedure_template_slots::procedure_template_id,
                ::aps_procedure_templates::procedure_template_slots::asset_model_namespace_id,
                ::aps_procedure_templates::procedure_template_slots::asset_model_id,
                ::aps_procedure_templates::procedure_template_slots::role_id,
                ::aps_procedure_templates::procedure_template_slots::organization_namespace_id,
                ::aps_procedure_templates::procedure_template_slots::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                weighed_with_model_namespace_id,
                weighed_with_model_id,
                weighed_with_model_organization_namespace_id,
                weighed_with_model_organization_id
            ),
            (
                ::aps_commercial_products::weighing_device_models::namespace_id,
                ::aps_commercial_products::weighing_device_models::id,
                ::aps_commercial_products::weighing_device_models::organization_namespace_id,
                ::aps_commercial_products::weighing_device_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                weighed_with_model_namespace_id,
                weighed_with_model_id,
                weighed_with_model_archived,
                weighed_with_model_organization_namespace_id,
                weighed_with_model_organization_id
            ),
            (
                ::aps_commercial_products::weighing_device_models::namespace_id,
                ::aps_commercial_products::weighing_device_models::id,
                ::aps_commercial_products::weighing_device_models::archived,
                ::aps_commercial_products::weighing_device_models::organization_namespace_id,
                ::aps_commercial_products::weighing_device_models::organization_id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = weighing_procedure_templates)]
    pub struct WeighingProcedureTemplate {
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
        /// Namespace of `weighed_asset_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        weighed_asset_slot_namespace_id: ::rosetta_uuid::Uuid,
        /// Slot declaring the `weighed_asset` assets.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        weighed_asset_slot_id: ::rosetta_uuid::Uuid,
        /// Namespace of `weighed_asset_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        weighed_asset_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Admissible model for the `weighed_asset` slot.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        weighed_asset_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `weighed_asset_model_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        weighed_asset_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `weighed_asset_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        weighed_asset_model_organization_id: ::rosetta_uuid::Uuid,
        /// Required role of the `weighed_asset` slot.
        #[table_model(generated)]
        weighed_asset_slot_role_id: String,
        /// Namespace of `weighed_with_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        weighed_with_slot_namespace_id: ::rosetta_uuid::Uuid,
        /// Slot declaring the `weighed_with` assets.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        weighed_with_slot_id: ::rosetta_uuid::Uuid,
        /// Namespace of `weighed_with_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        weighed_with_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Admissible model for the `weighed_with` slot.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        weighed_with_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `weighed_with_model_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        weighed_with_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `weighed_with_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        weighed_with_model_organization_id: ::rosetta_uuid::Uuid,
        /// Required role of the `weighed_with` slot.
        #[table_model(generated)]
        weighed_with_slot_role_id: String,
        /// Archive state inherited from this resource.
        #[same_as(aps_procedure_templates::procedure_templates::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by `weighed_asset_model_id`.
        #[table_model(database_default)]
        #[infallible]
        weighed_asset_model_archived: bool,
        /// Archive state of the row named by `weighed_with_model_id`.
        #[table_model(database_default)]
        #[infallible]
        weighed_with_model_archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        weighing_procedure_templates::namespace_id,
        weighing_procedure_templates::id,
        weighing_procedure_templates::organization_namespace_id,
        weighing_procedure_templates::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        weighing_procedure_templates::namespace_id,
        weighing_procedure_templates::id,
        weighing_procedure_templates::archived,
        weighing_procedure_templates::organization_namespace_id,
        weighing_procedure_templates::organization_id
    );
    impl ::diesel_builders::GetColumn<aps_procedure_templates::procedure_templates::namespace_id>
        for WeighingProcedureTemplate
    {
        fn get_column_ref(
            &self,
        ) -> &<weighing_procedure_templates::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedure_templates::procedure_templates::id>
        for WeighingProcedureTemplate
    {
        fn get_column_ref(
            &self,
        ) -> &<weighing_procedure_templates::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id>
        for WeighingProcedureTemplate
    {
        fn get_column_ref(
            &self,
        ) -> &<weighing_procedure_templates::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for WeighingProcedureTemplate {
        fn get_column_ref(
            &self,
        ) -> &<weighing_procedure_templates::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl WeighingProcedureTemplate {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> WeighingProcedureTemplateKey {
            WeighingProcedureTemplateKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `weighing_procedure_templates`.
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
    pub struct WeighingProcedureTemplateKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `weighing_procedure_templates` row from one
    /// key on its builder.
    pub trait SetWeighingProcedureTemplateKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: WeighingProcedureTemplateKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: WeighingProcedureTemplateKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetWeighingProcedureTemplateKey for T
    where
        T: ::diesel::associations::HasTable<Table = weighing_procedure_templates::table>
            + ::diesel_builders::SetColumn<weighing_procedure_templates::namespace_id>
            + ::diesel_builders::SetColumn<weighing_procedure_templates::id>
            + ::diesel_builders::SetColumn<
                ::aps_procedure_templates::procedure_templates::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_procedure_templates::procedure_templates::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: WeighingProcedureTemplateKey) -> &mut Self {
            ::diesel_builders::SetColumn::<weighing_procedure_templates::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<weighing_procedure_templates::id>::set_column(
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
    /// Checks and sets the primary key of a `weighing_procedure_templates` row
    /// from one key on its builder.
    pub trait TrySetWeighingProcedureTemplateKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: WeighingProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_key(
            mut self,
            key: WeighingProcedureTemplateKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetWeighingProcedureTemplateKey for T
    where
        T: ::diesel::associations::HasTable<Table = weighing_procedure_templates::table>
            + ::diesel_builders::TrySetColumn<weighing_procedure_templates::namespace_id>
            + ::diesel_builders::TrySetColumn<weighing_procedure_templates::id>
            + ::diesel_builders::TrySetColumn<
                ::aps_procedure_templates::procedure_templates::namespace_id,
            > + ::diesel_builders::TrySetColumn<::aps_procedure_templates::procedure_templates::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    weighing_procedure_templates::namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<weighing_procedure_templates::id>>::Error>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_procedure_templates::procedure_templates::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_procedure_templates::procedure_templates::id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    ::aps_resources::resources::namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<::aps_resources::resources::id>>::Error>,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: WeighingProcedureTemplateKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<
                weighing_procedure_templates::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<weighing_procedure_templates::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_templates::procedure_templates::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_templates::procedure_templates::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::resources::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_resources::resources::id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
        }
    }
    impl From<WeighingProcedureTemplateKey> for ::aps_procedure_templates::ProcedureTemplateKey {
        #[inline]
        fn from(key: WeighingProcedureTemplateKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<WeighingProcedureTemplateKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: WeighingProcedureTemplateKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<WeighingProcedureTemplateKey>
        for (weighing_procedure_templates::namespace_id, weighing_procedure_templates::id)
    {
        type Output = <(
            weighing_procedure_templates::namespace_id,
            weighing_procedure_templates::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: WeighingProcedureTemplateKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Shape of `weighing_procedure_templates` the procedure runner renders.
    pub const WEIGHING_PROCEDURE_TEMPLATES_SHAPE: procedure_like::shape::TemplateShape =
        procedure_like::shape::TemplateShape {
            table_name: "weighing_procedure_templates",
            setpoints: &[],
            slots: &[
                procedure_like::shape::SlotShape {
                    name: "weighed_asset",
                    role: procedure_like::shape::SlotRole::Input,
                    model_table_name: "physical_asset_models",
                    slot_column: "weighed_asset_slot_id",
                    model_column: "weighed_asset_model_id",
                    placed_into: None,
                    retrieved_from: None,
                },
                procedure_like::shape::SlotShape {
                    name: "weighed_with",
                    role: procedure_like::shape::SlotRole::Instrument,
                    model_table_name: "weighing_device_models",
                    slot_column: "weighed_with_slot_id",
                    model_column: "weighed_with_model_id",
                    placed_into: None,
                    retrieved_from: None,
                },
            ],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        weighing_procedure_templates,
        ::aps_resources::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        weighing_procedure_templates,
        ::aps_procedure_templates::procedure_template_slots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        weighing_procedure_templates,
        ::aps_procedure_templates::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        weighing_procedure_templates,
        ::aps_resources::resources
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        weighing_procedure_templates,
        ::aps_commercial_products::weighing_device_models
    );
}
pub use weighing_procedure_templates_model::*;
pub mod weighing_procedures_model {
    #[derive(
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
    /// Recorded execution of a weighing template.
    #[table_model(ancestors(aps_resources::resources, aps_procedure_templates::procedures))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (
                ::aps_procedure_templates::procedures::namespace_id,
                ::aps_procedure_templates::procedures::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                weighing_procedure_template_namespace_id,
                weighing_procedure_template_id,
                weighing_procedure_template_organization_namespace_id,
                weighing_procedure_template_organization_id
            ),
            (
                ::aps_weighing_procedure_templates::weighing_procedure_templates::namespace_id,
                ::aps_weighing_procedure_templates::weighing_procedure_templates::id,
                ::aps_weighing_procedure_templates::weighing_procedure_templates::organization_namespace_id,
                ::aps_weighing_procedure_templates::weighing_procedure_templates::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                weighing_procedure_template_namespace_id,
                weighing_procedure_template_id,
                weighing_procedure_template_archived,
                weighing_procedure_template_organization_namespace_id,
                weighing_procedure_template_organization_id
            ),
            (
                ::aps_weighing_procedure_templates::weighing_procedure_templates::namespace_id,
                ::aps_weighing_procedure_templates::weighing_procedure_templates::id,
                ::aps_weighing_procedure_templates::weighing_procedure_templates::archived,
                ::aps_weighing_procedure_templates::weighing_procedure_templates::organization_namespace_id,
                ::aps_weighing_procedure_templates::weighing_procedure_templates::organization_id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = weighing_procedures)]
    pub struct WeighingProcedure {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Identity shared with the parent procedure.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[same_as(aps_procedure_templates::procedures::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing the parent resource.
        #[same_as(aps_procedure_templates::procedures::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `weighing_procedure_template_id`.
        #[same_as(aps_procedure_templates::procedures::procedure_template_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        weighing_procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Typed template executed by this procedure.
        #[same_as(aps_procedure_templates::procedures::procedure_template_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        weighing_procedure_template_id: ::rosetta_uuid::Uuid,
        /// Namespace of `weighing_procedure_template_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        weighing_procedure_template_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `weighing_procedure_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        weighing_procedure_template_organization_id: ::rosetta_uuid::Uuid,
        /// Execution status copied from the parent procedure.
        #[same_as(aps_procedure_templates::procedures::status_id)]
        #[table_model(database_default)]
        #[infallible]
        status_id: String,
        /// Mass in kilograms.
        mass_kg: Option<f64>,
        /// Archive state inherited from this resource.
        #[same_as(aps_procedure_templates::procedures::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by `weighing_procedure_template_id`.
        #[table_model(database_default)]
        #[infallible]
        weighing_procedure_template_archived: bool,
    }
    impl ::diesel_builders::ValidateColumn<weighing_procedures::mass_kg>
        for <weighing_procedures::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(mass_kg: &f64) -> Result<(), Self::Error> {
            use diesel::Column;
            if ::sql_values::postgres::PgFloat8::from(*mass_kg)
                <= ::sql_values::postgres::PgFloat8::from(0f64)
            {
                return Err(::validation_errors::ValidationError::strictly_greater_than_value(
                    <crate::weighing_procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::weighing_procedures::mass_kg::NAME,
                    0f64,
                ));
            }
            if ::sql_values::postgres::PgFloat8::from(*mass_kg)
                >= ::sql_values::postgres::PgFloat8::from(f64::INFINITY)
            {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::weighing_procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::weighing_procedures::mass_kg::NAME],
                    "mass_kg < 'Infinity'::DOUBLE PRECISION",
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<weighing_procedures::table>
        for <weighing_procedures::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(status_id), Some(mass_kg)) = (
                <Self as diesel_builders::MayGetColumn<
                    weighing_procedures::status_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    weighing_procedures::mass_kg,
                >>::may_get_column_ref(self),
            ) && !((status_id.as_str() != "completed") || (*mass_kg).is_some())
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::weighing_procedures::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::weighing_procedures::status_id::NAME,
                            crate::weighing_procedures::mass_kg::NAME,
                        ],
                        "status_id <> 'completed' OR mass_kg IS NOT NULL",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedure_templates::procedures::namespace_id>
        for WeighingProcedure
    {
        fn get_column_ref(
            &self,
        ) -> &<weighing_procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedure_templates::procedures::id> for WeighingProcedure {
        fn get_column_ref(
            &self,
        ) -> &<weighing_procedures::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id> for WeighingProcedure {
        fn get_column_ref(
            &self,
        ) -> &<weighing_procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for WeighingProcedure {
        fn get_column_ref(
            &self,
        ) -> &<weighing_procedures::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl WeighingProcedure {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> WeighingProcedureKey {
            WeighingProcedureKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `weighing_procedures`.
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
    pub struct WeighingProcedureKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `weighing_procedures` row from one key on its
    /// builder.
    pub trait SetWeighingProcedureKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: WeighingProcedureKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: WeighingProcedureKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetWeighingProcedureKey for T
    where
        T: ::diesel::associations::HasTable<Table = weighing_procedures::table>
            + ::diesel_builders::SetColumn<weighing_procedures::namespace_id>
            + ::diesel_builders::SetColumn<weighing_procedures::id>
            + ::diesel_builders::SetColumn<::aps_procedure_templates::procedures::namespace_id>
            + ::diesel_builders::SetColumn<::aps_procedure_templates::procedures::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: WeighingProcedureKey) -> &mut Self {
            ::diesel_builders::SetColumn::<weighing_procedures::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<weighing_procedures::id>::set_column(self, key.id);
            ::diesel_builders::SetColumn::<
                ::aps_procedure_templates::procedures::namespace_id,
            >::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<::aps_procedure_templates::procedures::id>::set_column(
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
    /// Checks and sets the primary key of a `weighing_procedures` row from one
    /// key on its builder.
    pub trait TrySetWeighingProcedureKey: Sized {
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        fn try_key_ref(
            &mut self,
            key: WeighingProcedureKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError>;
        /// Checks and sets every column of the primary key from `key`.
        ///
        /// # Errors
        ///
        /// Returns a validation error if a column or a propagated value is
        /// rejected.
        #[inline]
        fn try_key(
            mut self,
            key: WeighingProcedureKey,
        ) -> Result<Self, ::validation_errors::ValidationError> {
            self.try_key_ref(key)?;
            Ok(self)
        }
    }
    impl<T> TrySetWeighingProcedureKey for T
    where
        T: ::diesel::associations::HasTable<Table = weighing_procedures::table>
            + ::diesel_builders::TrySetColumn<weighing_procedures::namespace_id>
            + ::diesel_builders::TrySetColumn<weighing_procedures::id>
            + ::diesel_builders::TrySetColumn<::aps_procedure_templates::procedures::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_procedure_templates::procedures::id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::TrySetColumn<::aps_resources::resources::id>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<weighing_procedures::namespace_id>>::Error,
        >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<weighing_procedures::id>>::Error>,
        ::validation_errors::ValidationError: From<
            <T as ::diesel_builders::ValidateColumn<
                ::aps_procedure_templates::procedures::namespace_id,
            >>::Error,
        >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    ::aps_procedure_templates::procedures::id,
                >>::Error,
            >,
        ::validation_errors::ValidationError:
            From<
                <T as ::diesel_builders::ValidateColumn<
                    ::aps_resources::resources::namespace_id,
                >>::Error,
            >,
        ::validation_errors::ValidationError:
            From<<T as ::diesel_builders::ValidateColumn<::aps_resources::resources::id>>::Error>,
    {
        #[inline]
        fn try_key_ref(
            &mut self,
            key: WeighingProcedureKey,
        ) -> Result<&mut Self, ::validation_errors::ValidationError> {
            ::diesel_builders::TrySetColumn::<weighing_procedures::namespace_id>::try_set_column(
                self,
                key.namespace_id,
            )?;
            ::diesel_builders::TrySetColumn::<weighing_procedures::id>::try_set_column(
                self, key.id,
            )?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_templates::procedures::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_procedure_templates::procedures::id,
            >::try_set_column(self, key.id)?;
            ::diesel_builders::TrySetColumn::<
                ::aps_resources::resources::namespace_id,
            >::try_set_column(self, key.namespace_id)?;
            ::diesel_builders::TrySetColumn::<::aps_resources::resources::id>::try_set_column(
                self, key.id,
            )?;
            Ok(self)
        }
    }
    impl From<WeighingProcedureKey> for ::aps_procedure_templates::ProcedureKey {
        #[inline]
        fn from(key: WeighingProcedureKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<WeighingProcedureKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: WeighingProcedureKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<WeighingProcedureKey>
        for (weighing_procedures::namespace_id, weighing_procedures::id)
    {
        type Output = <(
            weighing_procedures::namespace_id,
            weighing_procedures::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: WeighingProcedureKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    impl procedure_like::ProcedureTableLike for weighing_procedures::table {
        type ProcedureTemplateTable =
            aps_weighing_procedure_templates::weighing_procedure_templates::table;
    }
    /// Shape of `weighing_procedures` the procedure runner renders.
    pub const WEIGHING_PROCEDURES_SHAPE: procedure_like::shape::ProcedureShape =
        procedure_like::shape::ProcedureShape {
            table_name: "weighing_procedures",
            template_table_name: "weighing_procedure_templates",
            measurements: &[procedure_like::shape::ColumnShape {
                name: "mass_kg",
                label: Some("Mass in kilograms."),
                sql_type: procedure_like::shape::SqlType::DoublePrecision,
                unit: Some(procedure_like::shape::Unit::Kilogram),
                required: true,
            }],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        weighing_procedures,
        ::aps_procedure_templates::procedures
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        weighing_procedures,
        ::aps_resources::resources
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        weighing_procedures,
        ::aps_weighing_procedure_templates::weighing_procedure_templates
    );
}
pub use weighing_procedures_model::*;
