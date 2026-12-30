#![allow(ambiguous_glob_reexports, reason = "TableModel trait names can collide across tables")]
extern crate self as aps_retrieval_procedure_templates;
pub mod retrieval_procedure_templates_model {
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
    /// Typed slots and parameters for retrieval.
    #[table_model(ancestors(
        aps_resources::resources,
        aps_procedure_templates::procedure_templates
    ))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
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
                retrieved_from_slot_namespace_id,
                retrieved_from_slot_id,
                namespace_id,
                id,
                retrieved_from_model_namespace_id,
                retrieved_from_model_id,
                retrieved_from_slot_role_id,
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
                retrieved_from_model_namespace_id,
                retrieved_from_model_id,
                retrieved_from_model_organization_namespace_id,
                retrieved_from_model_organization_id
            ),
            (
                ::aps_container_models::container_models::namespace_id,
                ::aps_container_models::container_models::id,
                ::aps_container_models::container_models::organization_namespace_id,
                ::aps_container_models::container_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                retrieved_from_model_namespace_id,
                retrieved_from_model_id,
                retrieved_from_model_archived,
                retrieved_from_model_organization_namespace_id,
                retrieved_from_model_organization_id
            ),
            (
                ::aps_container_models::container_models::namespace_id,
                ::aps_container_models::container_models::id,
                ::aps_container_models::container_models::archived,
                ::aps_container_models::container_models::organization_namespace_id,
                ::aps_container_models::container_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                retrieved_asset_slot_namespace_id,
                retrieved_asset_slot_id,
                namespace_id,
                id,
                retrieved_from_slot_namespace_id,
                retrieved_from_slot_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_slot_roles::procedure_template_slots::namespace_id,
                ::aps_slot_roles::procedure_template_slots::id,
                ::aps_slot_roles::procedure_template_slots::procedure_template_namespace_id,
                ::aps_slot_roles::procedure_template_slots::procedure_template_id,
                ::aps_slot_roles::procedure_template_slots::retrieved_from_slot_namespace_id,
                ::aps_slot_roles::procedure_template_slots::retrieved_from_slot_id,
                ::aps_slot_roles::procedure_template_slots::organization_namespace_id,
                ::aps_slot_roles::procedure_template_slots::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                retrieved_asset_slot_namespace_id,
                retrieved_asset_slot_id,
                namespace_id,
                id,
                retrieved_asset_model_namespace_id,
                retrieved_asset_model_id,
                retrieved_asset_slot_role_id,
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
                retrieved_asset_model_namespace_id,
                retrieved_asset_model_id,
                retrieved_asset_model_organization_namespace_id,
                retrieved_asset_model_organization_id
            ),
            (
                ::aps_physical_asset_models::physical_asset_models::namespace_id,
                ::aps_physical_asset_models::physical_asset_models::id,
                ::aps_physical_asset_models::physical_asset_models::organization_namespace_id,
                ::aps_physical_asset_models::physical_asset_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                retrieved_asset_model_namespace_id,
                retrieved_asset_model_id,
                retrieved_asset_model_archived,
                retrieved_asset_model_organization_namespace_id,
                retrieved_asset_model_organization_id
            ),
            (
                ::aps_physical_asset_models::physical_asset_models::namespace_id,
                ::aps_physical_asset_models::physical_asset_models::id,
                ::aps_physical_asset_models::physical_asset_models::archived,
                ::aps_physical_asset_models::physical_asset_models::organization_namespace_id,
                ::aps_physical_asset_models::physical_asset_models::organization_id
            )
        )
    )]
    #[diesel(table_name = retrieval_procedure_templates)]
    pub struct RetrievalProcedureTemplate {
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
        /// Namespace of `retrieved_from_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        retrieved_from_slot_namespace_id: ::rosetta_uuid::Uuid,
        /// Slot declaring the `retrieved_from` assets.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        retrieved_from_slot_id: ::rosetta_uuid::Uuid,
        /// Namespace of `retrieved_from_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        retrieved_from_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Admissible model for the `retrieved_from` slot.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        retrieved_from_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `retrieved_from_model_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        retrieved_from_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `retrieved_from_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        retrieved_from_model_organization_id: ::rosetta_uuid::Uuid,
        /// Required role of the `retrieved_from` slot.
        #[table_model(generated)]
        retrieved_from_slot_role_id: String,
        /// Namespace of `retrieved_asset_slot_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        retrieved_asset_slot_namespace_id: ::rosetta_uuid::Uuid,
        /// Slot declaring the `retrieved_asset` assets.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        retrieved_asset_slot_id: ::rosetta_uuid::Uuid,
        /// Namespace of `retrieved_asset_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        retrieved_asset_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Admissible model for the `retrieved_asset` slot.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        retrieved_asset_model_id: ::rosetta_uuid::Uuid,
        /// Namespace of `retrieved_asset_model_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        retrieved_asset_model_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `retrieved_asset_model_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        retrieved_asset_model_organization_id: ::rosetta_uuid::Uuid,
        /// Required role of the `retrieved_asset` slot.
        #[table_model(generated)]
        retrieved_asset_slot_role_id: String,
        /// Archive state inherited from this resource.
        #[same_as(aps_procedure_templates::procedure_templates::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Archive state of the row named by `retrieved_from_model_id`.
        #[table_model(database_default)]
        #[infallible]
        retrieved_from_model_archived: bool,
        /// Archive state of the row named by `retrieved_asset_model_id`.
        #[table_model(database_default)]
        #[infallible]
        retrieved_asset_model_archived: bool,
    }
    ::diesel_builders::prelude::unique_index!(
        retrieval_procedure_templates::namespace_id,
        retrieval_procedure_templates::id,
        retrieval_procedure_templates::organization_namespace_id,
        retrieval_procedure_templates::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        retrieval_procedure_templates::namespace_id,
        retrieval_procedure_templates::id,
        retrieval_procedure_templates::archived,
        retrieval_procedure_templates::organization_namespace_id,
        retrieval_procedure_templates::organization_id
    );
    impl ::diesel_builders::ValidateRecord<retrieval_procedure_templates::table>
        for <retrieval_procedure_templates::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (
                Some(retrieved_from_slot_namespace_id),
                Some(retrieved_from_slot_id),
                Some(retrieved_asset_slot_namespace_id),
                Some(retrieved_asset_slot_id),
            ) = (
                <Self as diesel_builders::MayGetColumn<
                    retrieval_procedure_templates::retrieved_from_slot_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    retrieval_procedure_templates::retrieved_from_slot_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    retrieval_procedure_templates::retrieved_asset_slot_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    retrieval_procedure_templates::retrieved_asset_slot_id,
                >>::may_get_column_ref(self),
            ) && !((*retrieved_from_slot_namespace_id != *retrieved_asset_slot_namespace_id)
                || (*retrieved_from_slot_id != *retrieved_asset_slot_id))
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::retrieval_procedure_templates::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::retrieval_procedure_templates::retrieved_from_slot_namespace_id::NAME,
                            crate::retrieval_procedure_templates::retrieved_asset_slot_namespace_id::NAME,
                            crate::retrieval_procedure_templates::retrieved_from_slot_id::NAME,
                            crate::retrieval_procedure_templates::retrieved_asset_slot_id::NAME,
                        ],
                        "(retrieved_from_slot_namespace_id <> retrieved_asset_slot_namespace_id) OR (retrieved_from_slot_id <> retrieved_asset_slot_id)",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedure_templates::procedure_templates::namespace_id>
        for RetrievalProcedureTemplate
    {
        fn get_column_ref(
            &self,
        ) -> &<retrieval_procedure_templates::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedure_templates::procedure_templates::id>
        for RetrievalProcedureTemplate
    {
        fn get_column_ref(
            &self,
        ) -> &<retrieval_procedure_templates::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id>
        for RetrievalProcedureTemplate
    {
        fn get_column_ref(
            &self,
        ) -> &<retrieval_procedure_templates::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType{
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for RetrievalProcedureTemplate {
        fn get_column_ref(
            &self,
        ) -> &<retrieval_procedure_templates::id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.id
        }
    }
    impl RetrievalProcedureTemplate {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> RetrievalProcedureTemplateKey {
            RetrievalProcedureTemplateKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `retrieval_procedure_templates`.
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
    pub struct RetrievalProcedureTemplateKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `retrieval_procedure_templates` row from one
    /// key on its builder.
    pub trait SetRetrievalProcedureTemplateKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: RetrievalProcedureTemplateKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: RetrievalProcedureTemplateKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetRetrievalProcedureTemplateKey for T
    where
        T: ::diesel::associations::HasTable<Table = retrieval_procedure_templates::table>
            + ::diesel_builders::SetColumn<retrieval_procedure_templates::namespace_id>
            + ::diesel_builders::SetColumn<retrieval_procedure_templates::id>
            + ::diesel_builders::SetColumn<
                ::aps_procedure_templates::procedure_templates::namespace_id,
            > + ::diesel_builders::SetColumn<::aps_procedure_templates::procedure_templates::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: RetrievalProcedureTemplateKey) -> &mut Self {
            ::diesel_builders::SetColumn::<retrieval_procedure_templates::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<retrieval_procedure_templates::id>::set_column(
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
    impl From<RetrievalProcedureTemplateKey> for ::aps_procedure_templates::ProcedureTemplateKey {
        #[inline]
        fn from(key: RetrievalProcedureTemplateKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<RetrievalProcedureTemplateKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: RetrievalProcedureTemplateKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<RetrievalProcedureTemplateKey>
        for (retrieval_procedure_templates::namespace_id, retrieval_procedure_templates::id)
    {
        type Output = <(
            retrieval_procedure_templates::namespace_id,
            retrieval_procedure_templates::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: RetrievalProcedureTemplateKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Shape of `retrieval_procedure_templates` the procedure runner renders.
    pub const RETRIEVAL_PROCEDURE_TEMPLATES_SHAPE: procedure_like::shape::TemplateShape =
        procedure_like::shape::TemplateShape {
            table_name: "retrieval_procedure_templates",
            setpoints: &[],
            slots: &[
                procedure_like::shape::SlotShape {
                    name: "retrieved_from",
                    role: procedure_like::shape::SlotRole::Input,
                    model_table_name: "container_models",
                    slot_column: "retrieved_from_slot_id",
                    model_column: "retrieved_from_model_id",
                    placed_into: None,
                    retrieved_from: None,
                },
                procedure_like::shape::SlotShape {
                    name: "retrieved_asset",
                    role: procedure_like::shape::SlotRole::Input,
                    model_table_name: "physical_asset_models",
                    slot_column: "retrieved_asset_slot_id",
                    model_column: "retrieved_asset_model_id",
                    placed_into: None,
                    retrieved_from: Some("retrieved_from"),
                },
            ],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        retrieval_procedure_templates,
        ::aps_container_models::container_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        retrieval_procedure_templates,
        ::aps_physical_asset_models::physical_asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        retrieval_procedure_templates,
        ::aps_slot_roles::procedure_template_slots
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        retrieval_procedure_templates,
        ::aps_procedure_templates::procedure_templates
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        retrieval_procedure_templates,
        ::aps_resources::resources
    );
}
pub use retrieval_procedure_templates_model::*;
pub mod retrieval_procedures_model {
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
    /// Recorded execution of a retrieval template.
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
                retrieval_procedure_template_namespace_id,
                retrieval_procedure_template_id,
                retrieval_procedure_template_organization_namespace_id,
                retrieval_procedure_template_organization_id
            ),
            (
                ::aps_retrieval_procedure_templates::retrieval_procedure_templates::namespace_id,
                ::aps_retrieval_procedure_templates::retrieval_procedure_templates::id,
                ::aps_retrieval_procedure_templates::retrieval_procedure_templates::organization_namespace_id,
                ::aps_retrieval_procedure_templates::retrieval_procedure_templates::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                retrieval_procedure_template_namespace_id,
                retrieval_procedure_template_id,
                retrieval_procedure_template_archived,
                retrieval_procedure_template_organization_namespace_id,
                retrieval_procedure_template_organization_id
            ),
            (
                ::aps_retrieval_procedure_templates::retrieval_procedure_templates::namespace_id,
                ::aps_retrieval_procedure_templates::retrieval_procedure_templates::id,
                ::aps_retrieval_procedure_templates::retrieval_procedure_templates::archived,
                ::aps_retrieval_procedure_templates::retrieval_procedure_templates::organization_namespace_id,
                ::aps_retrieval_procedure_templates::retrieval_procedure_templates::organization_id
            )
        )
    )]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = retrieval_procedures)]
    pub struct RetrievalProcedure {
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
        /// Namespace of `retrieval_procedure_template_id`.
        #[same_as(aps_procedure_statuses::procedures::procedure_template_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        retrieval_procedure_template_namespace_id: ::rosetta_uuid::Uuid,
        /// Typed template executed by this procedure.
        #[same_as(aps_procedure_statuses::procedures::procedure_template_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        retrieval_procedure_template_id: ::rosetta_uuid::Uuid,
        /// Namespace of `retrieval_procedure_template_organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        retrieval_procedure_template_organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the row named by
        /// `retrieval_procedure_template_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        retrieval_procedure_template_organization_id: ::rosetta_uuid::Uuid,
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
        /// Archive state of the row named by `retrieval_procedure_template_id`.
        #[table_model(database_default)]
        #[infallible]
        retrieval_procedure_template_archived: bool,
    }
    impl ::diesel_builders::GetColumn<aps_procedure_statuses::procedures::namespace_id>
        for RetrievalProcedure
    {
        fn get_column_ref(
            &self,
        ) -> &<retrieval_procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_procedure_statuses::procedures::id> for RetrievalProcedure {
        fn get_column_ref(
            &self,
        ) -> &<retrieval_procedures::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id> for RetrievalProcedure {
        fn get_column_ref(
            &self,
        ) -> &<retrieval_procedures::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType
        {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for RetrievalProcedure {
        fn get_column_ref(
            &self,
        ) -> &<retrieval_procedures::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl RetrievalProcedure {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> RetrievalProcedureKey {
            RetrievalProcedureKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `retrieval_procedures`.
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
    pub struct RetrievalProcedureKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `retrieval_procedures` row from one key on its
    /// builder.
    pub trait SetRetrievalProcedureKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: RetrievalProcedureKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: RetrievalProcedureKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetRetrievalProcedureKey for T
    where
        T: ::diesel::associations::HasTable<Table = retrieval_procedures::table>
            + ::diesel_builders::SetColumn<retrieval_procedures::namespace_id>
            + ::diesel_builders::SetColumn<retrieval_procedures::id>
            + ::diesel_builders::SetColumn<::aps_procedure_statuses::procedures::namespace_id>
            + ::diesel_builders::SetColumn<::aps_procedure_statuses::procedures::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: RetrievalProcedureKey) -> &mut Self {
            ::diesel_builders::SetColumn::<retrieval_procedures::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<retrieval_procedures::id>::set_column(self, key.id);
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
    impl From<RetrievalProcedureKey> for ::aps_procedure_statuses::ProcedureKey {
        #[inline]
        fn from(key: RetrievalProcedureKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl From<RetrievalProcedureKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: RetrievalProcedureKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<RetrievalProcedureKey>
        for (retrieval_procedures::namespace_id, retrieval_procedures::id)
    {
        type Output = <(
            retrieval_procedures::namespace_id,
            retrieval_procedures::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: RetrievalProcedureKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    impl procedure_like::ProcedureTableLike for retrieval_procedures::table {
        type ProcedureTemplateTable =
            aps_retrieval_procedure_templates::retrieval_procedure_templates::table;
    }
    /// Shape of `retrieval_procedures` the procedure runner renders.
    pub const RETRIEVAL_PROCEDURES_SHAPE: procedure_like::shape::ProcedureShape =
        procedure_like::shape::ProcedureShape {
            table_name: "retrieval_procedures",
            template_table_name: "retrieval_procedure_templates",
            measurements: &[],
        };
    ::diesel::allow_tables_to_appear_in_same_query!(
        retrieval_procedures,
        ::aps_procedure_statuses::procedures
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        retrieval_procedures,
        ::aps_resources::resources
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        retrieval_procedures,
        ::aps_retrieval_procedure_templates::retrieval_procedure_templates
    );
}
pub use retrieval_procedures_model::*;
