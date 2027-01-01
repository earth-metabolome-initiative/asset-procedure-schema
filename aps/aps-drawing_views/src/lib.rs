#![allow(ambiguous_glob_reexports, reason = "TableModel trait names can collide across tables")]
extern crate self as aps_drawing_views;
pub mod asset_model_drawings_model {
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
    /// The drawing showing an asset model in one view. A model with any drawing
    /// has one in the view `front`, and a model with none takes every view of
    /// its nearest ancestor that has drawings.
    #[diesel(belongs_to(aps_drawing_views::DrawingView, foreign_key = view_id))]
    #[diesel(primary_key(asset_model_namespace_id, asset_model_id, view_id))]
    #[table_model(
        foreign_key(
            (
                asset_model_namespace_id,
                asset_model_id,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_asset_models::asset_models::namespace_id,
                ::aps_asset_models::asset_models::id,
                ::aps_asset_models::asset_models::organization_namespace_id,
                ::aps_asset_models::asset_models::organization_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (asset_model_namespace_id, asset_model_id, front_view_id),
            (
                asset_model_drawings::asset_model_namespace_id,
                asset_model_drawings::asset_model_id,
                asset_model_drawings::view_id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (
                asset_model_namespace_id,
                asset_model_id,
                archived,
                organization_namespace_id,
                organization_id
            ),
            (
                ::aps_asset_models::asset_models::namespace_id,
                ::aps_asset_models::asset_models::id,
                ::aps_asset_models::asset_models::archived,
                ::aps_asset_models::asset_models::organization_namespace_id,
                ::aps_asset_models::asset_models::organization_id
            )
        )
    )]
    #[table_model(foreign_key((view_id), (::aps_drawing_views::drawing_views::id)))]
    #[table_model(
        foreign_key(
            (drawing_namespace_id, drawing_id),
            (
                ::aps_drawing_views::drawings::namespace_id,
                ::aps_drawing_views::drawings::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (drawing_namespace_id, drawing_id, drawing_archived),
            (
                ::aps_drawing_views::drawings::namespace_id,
                ::aps_drawing_views::drawings::id,
                ::aps_drawing_views::drawings::archived
            )
        )
    )]
    #[diesel(table_name = asset_model_drawings)]
    pub struct AssetModelDrawing {
        /// Namespace of `asset_model_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        asset_model_namespace_id: ::rosetta_uuid::Uuid,
        /// Model the drawing shows.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        asset_model_id: ::rosetta_uuid::Uuid,
        /// View the drawing shows the model in.
        view_id: String,
        /// Namespace of `organization_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization owning the model.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Constant `front`, the view a model with any drawing has.
        #[table_model(generated)]
        front_view_id: String,
        /// Namespace of `drawing_id`.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        drawing_namespace_id: ::rosetta_uuid::Uuid,
        /// Drawing showing the model.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        drawing_id: ::rosetta_uuid::Uuid,
        /// Archive state inherited from the model.
        #[table_model(database_default)]
        archived: bool,
        /// Archive state of the row named by `drawing_id`.
        #[table_model(database_default)]
        drawing_archived: bool,
    }
    impl AssetModelDrawing {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> AssetModelDrawingKey {
            AssetModelDrawingKey {
                asset_model_namespace_id: self.asset_model_namespace_id,
                asset_model_id: self.asset_model_id,
                view_id: self.view_id.clone(),
            }
        }
        /// Returns the key of the `asset_model_drawings` row that foreign key
        /// `asset_model_drawings (asset_model_namespace_id, asset_model_id,
        /// front_view_id) REFERENCES asset_model_drawings
        /// (asset_model_namespace_id, asset_model_id, view_id)` references.
        #[inline]
        #[must_use]
        pub fn front_key(&self) -> AssetModelDrawingKey {
            AssetModelDrawingKey {
                asset_model_namespace_id: self.asset_model_namespace_id,
                asset_model_id: self.asset_model_id,
                view_id: self.front_view_id.clone(),
            }
        }
        /// Returns the key of the `drawings` row that foreign key
        /// `asset_model_drawings (drawing_namespace_id, drawing_id) REFERENCES
        /// drawings (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn drawing_key(&self) -> ::aps_drawing_views::DrawingKey {
            ::aps_drawing_views::DrawingKey {
                namespace_id: self.drawing_namespace_id,
                id: self.drawing_id,
            }
        }
    }
    /// The primary key of a row of `asset_model_drawings`.
    #[derive(
        Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq, ::serde::Serialize, ::serde::Deserialize,
    )]
    pub struct AssetModelDrawingKey {
        /// The `asset_model_namespace_id` column of the key.
        pub asset_model_namespace_id: ::rosetta_uuid::Uuid,
        /// The `asset_model_id` column of the key.
        pub asset_model_id: ::rosetta_uuid::Uuid,
        /// The `view_id` column of the key.
        pub view_id: String,
    }
    /// Sets the primary key of a `asset_model_drawings` row from one key on its
    /// builder.
    pub trait SetAssetModelDrawingKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: AssetModelDrawingKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: AssetModelDrawingKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetAssetModelDrawingKey for T
    where
        T: ::diesel::associations::HasTable<Table = asset_model_drawings::table>
            + ::diesel_builders::SetColumn<asset_model_drawings::asset_model_namespace_id>
            + ::diesel_builders::SetColumn<asset_model_drawings::asset_model_id>
            + ::diesel_builders::SetColumn<asset_model_drawings::view_id>,
    {
        #[inline]
        fn key_ref(&mut self, key: AssetModelDrawingKey) -> &mut Self {
            ::diesel_builders::SetColumn::<
                asset_model_drawings::asset_model_namespace_id,
            >::set_column(self, key.asset_model_namespace_id);
            ::diesel_builders::SetColumn::<asset_model_drawings::asset_model_id>::set_column(
                self,
                key.asset_model_id,
            );
            ::diesel_builders::SetColumn::<asset_model_drawings::view_id>::set_column(
                self,
                key.view_id,
            );
            self
        }
    }
    impl ::diesel::expression_methods::EqAll<AssetModelDrawingKey>
        for (
            asset_model_drawings::asset_model_namespace_id,
            asset_model_drawings::asset_model_id,
            asset_model_drawings::view_id,
        )
    {
        type Output = <(
            asset_model_drawings::asset_model_namespace_id,
            asset_model_drawings::asset_model_id,
            asset_model_drawings::view_id,
        ) as ::diesel::expression_methods::EqAll<(
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            String,
        )>>::Output;
        #[inline]
        fn eq_all(self, key: AssetModelDrawingKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(
                self,
                (key.asset_model_namespace_id, key.asset_model_id, key.view_id),
            )
        }
    }
    /// Sets the `drawing_namespace_id, drawing_id` columns of a
    /// `asset_model_drawings` row from one key on its builder.
    pub trait SetAssetModelDrawingDrawingKey: Sized {
        /// Sets `drawing_namespace_id`, `drawing_id` from `key`.
        fn drawing_key_ref(&mut self, key: ::aps_drawing_views::DrawingKey) -> &mut Self;
        /// Sets `drawing_namespace_id`, `drawing_id` from `key`.
        #[inline]
        #[must_use]
        fn drawing_key(mut self, key: ::aps_drawing_views::DrawingKey) -> Self {
            self.drawing_key_ref(key);
            self
        }
    }
    impl<T> SetAssetModelDrawingDrawingKey for T
    where
        T: ::diesel_builders::SetColumn<asset_model_drawings::drawing_namespace_id>
            + ::diesel_builders::SetColumn<asset_model_drawings::drawing_id>,
    {
        #[inline]
        fn drawing_key_ref(&mut self, key: ::aps_drawing_views::DrawingKey) -> &mut Self {
            ::diesel_builders::SetColumn::<asset_model_drawings::drawing_namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<asset_model_drawings::drawing_id>::set_column(
                self, key.id,
            );
            self
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        asset_model_drawings,
        ::aps_asset_models::asset_models
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        asset_model_drawings,
        ::aps_drawing_views::drawing_views
    );
    ::diesel::allow_tables_to_appear_in_same_query!(
        asset_model_drawings,
        ::aps_drawing_views::drawings
    );
}
pub use asset_model_drawings_model::*;
pub mod drawing_views_model {
    #[derive(
        Clone,
        Default,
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
    /// Views an asset model may have a drawing in. `front` is the usual one,
    /// `above` looks down on the asset, `folding` and `shut` show a wrap while
    /// it is folded and once it is, `lifted`, `fruiting` and `habitat` show a
    /// plant out of the ground, in fruit and where it grows, `without-places`
    /// shows an instrument without the places it takes vials from, and
    /// `piece-0` to `piece-2` show a sample broken small. `detail-flower`,
    /// `detail-leaf`, `detail-herbivory` and `detail-refuge` show the flower, a
    /// leaf, an eaten leaf and the eggs under a leaf of a plant from close by,
    /// `flower-head` shows its flower head alone, `edge` and `habitat-edge`
    /// show the paper edge around it in `front` and in `habitat`, and `cloud`
    /// shows the ellipses a gaussian splat renders it with. `shelved-shut` and
    /// `shelved-packed` show a box of vials, shut and packed, small on the
    /// shelf of a freezer. A state sharing the anchors of a drawing stays
    /// inside it.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(table_name = drawing_views)]
    pub struct DrawingView {
        /// View name.
        id: String,
    }
    impl ::diesel_builders::ValidateColumn<drawing_views::id>
        for <drawing_views::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(id: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if id.is_empty() {
                return Err(::validation_errors::ValidationError::empty(
                    <crate::drawing_views::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::drawing_views::id::NAME,
                ));
            }
            if id.chars().count() > 63usize {
                return Err(::validation_errors::ValidationError::exceeds_max_length(
                    <crate::drawing_views::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::drawing_views::id::NAME,
                    63usize,
                ));
            }
            Ok(())
        }
    }
}
pub use drawing_views_model::*;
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
