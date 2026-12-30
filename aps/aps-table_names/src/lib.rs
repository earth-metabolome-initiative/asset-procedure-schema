#![allow(ambiguous_glob_reexports, reason = "TableModel trait names can collide across tables")]
extern crate self as aps_table_names;
pub mod brands_model {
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
        ::diesel::Associations,
        ::diesel_builders::prelude::TableModel,
    )]
    /// Project-scoped brand catalog.
    #[table_model(ancestors(aps_resources::resources))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(belongs_to(aps_table_names::TableName, foreign_key = table_name_id))]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (::aps_resources::resources::namespace_id, ::aps_resources::resources::id)
        )
    )]
    #[table_model(foreign_key((table_name_id), (::aps_table_names::table_names::id)))]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = brands)]
    pub struct Brand {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Resource identity.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[same_as(aps_resources::resources::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing this resource.
        #[same_as(aps_resources::resources::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `project_id`.
        #[same_as(aps_resources::resources::parent_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        project_namespace_id: ::rosetta_uuid::Uuid,
        /// Project containing this ownable.
        #[same_as(aps_resources::resources::parent_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        project_id: ::rosetta_uuid::Uuid,
        /// Concrete APS table holding this row.
        #[diesel(sql_type = ::aps_public_table_kind::sql_types::TableKind)]
        table_name_id: ::aps_public_table_kind::TableKind,
        /// Brand display name.
        name: String,
        /// Archive state inherited from this resource.
        #[same_as(aps_resources::resources::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Resource kind fixed to `'ownable'`.
        #[same_as(aps_resources::resources::kind)]
        #[table_model(database_default)]
        #[diesel(sql_type = ::aps_authz_resource_kind::sql_types::ResourceKind)]
        kind: ::aps_authz_resource_kind::ResourceKind,
    }
    ::diesel_builders::prelude::unique_index!(
        brands::namespace_id,
        brands::id,
        brands::organization_namespace_id,
        brands::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        brands::project_namespace_id,
        brands::project_id,
        brands::name,
        brands::organization_namespace_id,
        brands::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        brands::namespace_id,
        brands::id,
        brands::archived,
        brands::organization_namespace_id,
        brands::organization_id
    );
    impl ::diesel_builders::ValidateColumn<brands::table_name_id>
        for <brands::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(
            table_name_id: &::aps_public_table_kind::TableKind,
        ) -> Result<(), Self::Error> {
            use diesel::Column;
            if *table_name_id != ::aps_public_table_kind::TableKind::Brands {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::brands::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::brands::table_name_id::NAME],
                    "table_name_id = 'brands'::table_kind",
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<brands::name>
        for <brands::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(name: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if name.is_empty() {
                return Err(::validation_errors::ValidationError::empty(
                    <crate::brands::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::brands::name::NAME,
                ));
            }
            if name.chars().count() > 255usize {
                return Err(::validation_errors::ValidationError::exceeds_max_length(
                    <crate::brands::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::brands::name::NAME,
                    255usize,
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<brands::kind>
        for <brands::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(
            kind: &::aps_authz_resource_kind::ResourceKind,
        ) -> Result<(), Self::Error> {
            use diesel::Column;
            if *kind != ::aps_authz_resource_kind::ResourceKind::Ownable {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::brands::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::brands::kind::NAME],
                    "kind = 'ownable'::authz.resource_kind",
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id> for Brand {
        fn get_column_ref(
            &self,
        ) -> &<brands::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for Brand {
        fn get_column_ref(&self) -> &<brands::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl Brand {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> BrandKey {
            BrandKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `brands`.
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
    pub struct BrandKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `brands` row from one key on its builder.
    pub trait SetBrandKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: BrandKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: BrandKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetBrandKey for T
    where
        T: ::diesel::associations::HasTable<Table = brands::table>
            + ::diesel_builders::SetColumn<brands::namespace_id>
            + ::diesel_builders::SetColumn<brands::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: BrandKey) -> &mut Self {
            ::diesel_builders::SetColumn::<brands::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<brands::id>::set_column(self, key.id);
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
    impl From<BrandKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: BrandKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<BrandKey> for (brands::namespace_id, brands::id) {
        type Output = <(brands::namespace_id, brands::id) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: BrandKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(brands, ::aps_resources::resources);
    ::diesel::allow_tables_to_appear_in_same_query!(brands, ::aps_table_names::table_names);
}
pub use brands_model::*;
pub mod drawings_model {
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
        ::diesel::Associations,
        ::diesel_builders::prelude::TableModel,
    )]
    /// Drawings showing asset models in procedure animations, each one `svgoat`
    /// asset whose `part-NAME` groups models may show alone. A drawing is a
    /// connetto `resource` of kind `'ownable'` living in one project, whose
    /// name is unique within that project.
    #[table_model(ancestors(aps_resources::resources))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(belongs_to(aps_table_names::TableName, foreign_key = table_name_id))]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(
        foreign_key(
            (namespace_id, id),
            (::aps_resources::resources::namespace_id, ::aps_resources::resources::id)
        )
    )]
    #[table_model(foreign_key((table_name_id), (::aps_table_names::table_names::id)))]
    #[table_model(default(
        aps_resources::resources::kind,
        ::aps_authz_resource_kind::ResourceKind::Ownable
    ))]
    #[diesel(table_name = drawings)]
    pub struct Drawing {
        /// Namespace this row's identifier lives in.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Resource identity.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of `organization_id`.
        #[same_as(aps_resources::resources::organization_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Organization containing this resource.
        #[same_as(aps_resources::resources::organization_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of `project_id`.
        #[same_as(aps_resources::resources::parent_namespace_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        project_namespace_id: ::rosetta_uuid::Uuid,
        /// Project containing this ownable.
        #[same_as(aps_resources::resources::parent_id)]
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        project_id: ::rosetta_uuid::Uuid,
        /// Concrete APS table holding this row.
        #[diesel(sql_type = ::aps_public_table_kind::sql_types::TableKind)]
        table_name_id: ::aps_public_table_kind::TableKind,
        /// Name, unique within the project.
        name: String,
        /// Free-text description.
        description: Option<String>,
        /// SVG text of the `svgoat` asset, at most 1 MiB.
        svg: String,
        /// Archive state inherited from this resource.
        #[same_as(aps_resources::resources::archived)]
        #[table_model(database_default)]
        #[infallible]
        archived: bool,
        /// Resource kind fixed to `'ownable'`.
        #[same_as(aps_resources::resources::kind)]
        #[table_model(database_default)]
        #[diesel(sql_type = ::aps_authz_resource_kind::sql_types::ResourceKind)]
        kind: ::aps_authz_resource_kind::ResourceKind,
    }
    ::diesel_builders::prelude::unique_index!(
        drawings::project_namespace_id,
        drawings::project_id,
        drawings::name,
        drawings::organization_namespace_id,
        drawings::organization_id
    );
    ::diesel_builders::prelude::unique_index!(
        drawings::namespace_id,
        drawings::id,
        drawings::archived
    );
    impl ::diesel_builders::ValidateColumn<drawings::table_name_id>
        for <drawings::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(
            table_name_id: &::aps_public_table_kind::TableKind,
        ) -> Result<(), Self::Error> {
            use diesel::Column;
            if *table_name_id != ::aps_public_table_kind::TableKind::Drawings {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::drawings::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::drawings::table_name_id::NAME],
                    "table_name_id = 'drawings'::table_kind",
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<drawings::name>
        for <drawings::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(name: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if name.is_empty() {
                return Err(::validation_errors::ValidationError::empty(
                    <crate::drawings::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::drawings::name::NAME,
                ));
            }
            if name.chars().count() > 255usize {
                return Err(::validation_errors::ValidationError::exceeds_max_length(
                    <crate::drawings::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::drawings::name::NAME,
                    255usize,
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<drawings::description>
        for <drawings::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(description: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if description.is_empty() {
                return Err(::validation_errors::ValidationError::empty(
                    <crate::drawings::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::drawings::description::NAME,
                ));
            }
            if description.chars().count() > 8192usize {
                return Err(::validation_errors::ValidationError::exceeds_max_length(
                    <crate::drawings::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::drawings::description::NAME,
                    8192usize,
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<drawings::svg>
        for <drawings::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(svg: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if svg.is_empty() {
                return Err(::validation_errors::ValidationError::empty(
                    <crate::drawings::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::drawings::svg::NAME,
                ));
            }
            if svg.as_str().len() > 1048576usize {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::drawings::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::drawings::svg::NAME],
                    "octet_length(svg) <= 1048576",
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<drawings::kind>
        for <drawings::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(
            kind: &::aps_authz_resource_kind::ResourceKind,
        ) -> Result<(), Self::Error> {
            use diesel::Column;
            if *kind != ::aps_authz_resource_kind::ResourceKind::Ownable {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::drawings::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::drawings::kind::NAME],
                    "kind = 'ownable'::authz.resource_kind",
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id> for Drawing {
        fn get_column_ref(
            &self,
        ) -> &<drawings::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_resources::resources::id> for Drawing {
        fn get_column_ref(&self) -> &<drawings::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl Drawing {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> DrawingKey {
            DrawingKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `drawings`.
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
    pub struct DrawingKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `drawings` row from one key on its builder.
    pub trait SetDrawingKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: DrawingKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: DrawingKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetDrawingKey for T
    where
        T: ::diesel::associations::HasTable<Table = drawings::table>
            + ::diesel_builders::SetColumn<drawings::namespace_id>
            + ::diesel_builders::SetColumn<drawings::id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
            + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: DrawingKey) -> &mut Self {
            ::diesel_builders::SetColumn::<drawings::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<drawings::id>::set_column(self, key.id);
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
    impl From<DrawingKey> for ::aps_resources::ResourceKey {
        #[inline]
        fn from(key: DrawingKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<DrawingKey> for (drawings::namespace_id, drawings::id) {
        type Output =
            <(drawings::namespace_id, drawings::id) as ::diesel::expression_methods::EqAll<(
                ::rosetta_uuid::Uuid,
                ::rosetta_uuid::Uuid,
            )>>::Output;
        #[inline]
        fn eq_all(self, key: DrawingKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(drawings, ::aps_resources::resources);
    ::diesel::allow_tables_to_appear_in_same_query!(drawings, ::aps_table_names::table_names);
}
pub use drawings_model::*;
pub mod table_name_admitted_parents_model {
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
    /// Tables whose rows a model of another table may name as its parent model
    /// without extending them, such as the product a lot model belongs to. A
    /// model's parent sits on the model's table, a table it extends, or an
    /// admitted parent table of one of those or a table extending it. Each
    /// slice seeds the rows of the tables it creates.
    #[diesel(primary_key(table_name_id, parent_table_name_id))]
    #[table_model(foreign_key((table_name_id), (::aps_table_names::table_names::id)))]
    #[table_model(
        foreign_key((parent_table_name_id), (::aps_table_names::table_names::id))
    )]
    #[diesel(table_name = table_name_admitted_parents)]
    pub struct TableNameAdmittedParent {
        /// Table of the model naming the parent.
        #[diesel(sql_type = ::aps_public_table_kind::sql_types::TableKind)]
        table_name_id: ::aps_public_table_kind::TableKind,
        /// Table the parent model may sit on.
        #[diesel(sql_type = ::aps_public_table_kind::sql_types::TableKind)]
        parent_table_name_id: ::aps_public_table_kind::TableKind,
    }
    impl TableNameAdmittedParent {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> TableNameAdmittedParentKey {
            TableNameAdmittedParentKey {
                table_name_id: self.table_name_id,
                parent_table_name_id: self.parent_table_name_id,
            }
        }
    }
    /// The primary key of a row of `table_name_admitted_parents`.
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
    pub struct TableNameAdmittedParentKey {
        /// The `table_name_id` column of the key.
        pub table_name_id: ::aps_public_table_kind::TableKind,
        /// The `parent_table_name_id` column of the key.
        pub parent_table_name_id: ::aps_public_table_kind::TableKind,
    }
    /// Sets the primary key of a `table_name_admitted_parents` row from one key
    /// on its builder.
    pub trait SetTableNameAdmittedParentKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: TableNameAdmittedParentKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: TableNameAdmittedParentKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetTableNameAdmittedParentKey for T
    where
        T: ::diesel::associations::HasTable<Table = table_name_admitted_parents::table>
            + ::diesel_builders::SetColumn<table_name_admitted_parents::table_name_id>
            + ::diesel_builders::SetColumn<table_name_admitted_parents::parent_table_name_id>,
    {
        #[inline]
        fn key_ref(&mut self, key: TableNameAdmittedParentKey) -> &mut Self {
            ::diesel_builders::SetColumn::<table_name_admitted_parents::table_name_id>::set_column(
                self,
                key.table_name_id,
            );
            ::diesel_builders::SetColumn::<
                table_name_admitted_parents::parent_table_name_id,
            >::set_column(self, key.parent_table_name_id);
            self
        }
    }
    impl ::diesel::expression_methods::EqAll<TableNameAdmittedParentKey>
        for (
            table_name_admitted_parents::table_name_id,
            table_name_admitted_parents::parent_table_name_id,
        )
    {
        type Output = <(
            table_name_admitted_parents::table_name_id,
            table_name_admitted_parents::parent_table_name_id,
        ) as ::diesel::expression_methods::EqAll<(
            ::aps_public_table_kind::TableKind,
            ::aps_public_table_kind::TableKind,
        )>>::Output;
        #[inline]
        fn eq_all(self, key: TableNameAdmittedParentKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(
                self,
                (key.table_name_id, key.parent_table_name_id),
            )
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        table_name_admitted_parents,
        ::aps_table_names::table_names
    );
}
pub use table_name_admitted_parents_model::*;
pub mod table_name_ancestors_model {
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
    /// Reflexive transitive closure of the APS table tree, one row for a table
    /// and every table it extends, so a row of a subtype table can be checked
    /// against the `table_name_id` of its root row. Each slice seeds the rows
    /// of the tables it creates.
    #[diesel(primary_key(descendant_table_name_id, ancestor_table_name_id))]
    #[table_model(
        foreign_key((descendant_table_name_id), (::aps_table_names::table_names::id))
    )]
    #[table_model(
        foreign_key((ancestor_table_name_id), (::aps_table_names::table_names::id))
    )]
    #[diesel(table_name = table_name_ancestors)]
    pub struct TableNameAncestor {
        /// Table whose ancestors the row lists.
        #[diesel(sql_type = ::aps_public_table_kind::sql_types::TableKind)]
        descendant_table_name_id: ::aps_public_table_kind::TableKind,
        /// Table the descendant extends, or the descendant itself.
        #[diesel(sql_type = ::aps_public_table_kind::sql_types::TableKind)]
        ancestor_table_name_id: ::aps_public_table_kind::TableKind,
    }
    impl TableNameAncestor {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> TableNameAncestorKey {
            TableNameAncestorKey {
                descendant_table_name_id: self.descendant_table_name_id,
                ancestor_table_name_id: self.ancestor_table_name_id,
            }
        }
    }
    /// The primary key of a row of `table_name_ancestors`.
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
    pub struct TableNameAncestorKey {
        /// The `descendant_table_name_id` column of the key.
        pub descendant_table_name_id: ::aps_public_table_kind::TableKind,
        /// The `ancestor_table_name_id` column of the key.
        pub ancestor_table_name_id: ::aps_public_table_kind::TableKind,
    }
    /// Sets the primary key of a `table_name_ancestors` row from one key on its
    /// builder.
    pub trait SetTableNameAncestorKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: TableNameAncestorKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: TableNameAncestorKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetTableNameAncestorKey for T
    where
        T: ::diesel::associations::HasTable<Table = table_name_ancestors::table>
            + ::diesel_builders::SetColumn<table_name_ancestors::descendant_table_name_id>
            + ::diesel_builders::SetColumn<table_name_ancestors::ancestor_table_name_id>,
    {
        #[inline]
        fn key_ref(&mut self, key: TableNameAncestorKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                table_name_ancestors::descendant_table_name_id,
            >::set_column(self, key.descendant_table_name_id);
            ::diesel_builders::SetColumn::<
                table_name_ancestors::ancestor_table_name_id,
            >::set_column(self, key.ancestor_table_name_id);
            self
        }
    }
    impl ::diesel::expression_methods::EqAll<TableNameAncestorKey>
        for (
            table_name_ancestors::descendant_table_name_id,
            table_name_ancestors::ancestor_table_name_id,
        )
    {
        type Output = <(
            table_name_ancestors::descendant_table_name_id,
            table_name_ancestors::ancestor_table_name_id,
        ) as ::diesel::expression_methods::EqAll<(
            ::aps_public_table_kind::TableKind,
            ::aps_public_table_kind::TableKind,
        )>>::Output;
        #[inline]
        fn eq_all(self, key: TableNameAncestorKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(
                self,
                (key.descendant_table_name_id, key.ancestor_table_name_id),
            )
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        table_name_ancestors,
        ::aps_table_names::table_names
    );
}
pub use table_name_ancestors_model::*;
pub mod table_names_model {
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
    /// Registry of APS tables, named by the `table_name_id` column of every
    /// root row so a client can resolve the most concrete table holding a
    /// `resource`.
    #[table_model(foreign_key((instance_table_name_id), (table_names::id)))]
    #[diesel(table_name = table_names)]
    pub struct TableName {
        /// Name of the APS table.
        #[diesel(sql_type = ::aps_public_table_kind::sql_types::TableKind)]
        id: ::aps_public_table_kind::TableKind,
        /// Table holding the instances of an asset model or procedure template
        /// table's rows, the asset table whose model column references the
        /// model table or the procedure table of a procedure template table.
        /// NULL for every other table. The slice creating the instance table
        /// seeds it.
        #[diesel(sql_type = ::aps_public_table_kind::sql_types::TableKind)]
        instance_table_name_id: Option<::aps_public_table_kind::TableKind>,
    }
}
pub use table_names_model::*;
