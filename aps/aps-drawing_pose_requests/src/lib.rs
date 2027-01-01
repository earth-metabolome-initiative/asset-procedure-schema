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
/// Requests of devices for poses `drawing_poses` lacks, each naming the models
/// the lab scenes show. The service deletes a request once its poses are
/// stored.
#[diesel(primary_key(namespace_id, id))]
#[table_model(
    foreign_key(
        (organization_namespace_id, organization_id),
        (
            ::aps_organizations::organizations::namespace_id,
            ::aps_organizations::organizations::id
        )
    )
)]
#[table_model(
    foreign_key(
        (ball_model_namespace_id, ball_model_id),
        (
            ::aps_asset_models::asset_models::namespace_id,
            ::aps_asset_models::asset_models::id
        )
    )
)]
#[table_model(
    foreign_key(
        (centrifuge_model_namespace_id, centrifuge_model_id),
        (
            ::aps_asset_models::asset_models::namespace_id,
            ::aps_asset_models::asset_models::id
        )
    )
)]
#[table_model(
    foreign_key(
        (dispenser_model_namespace_id, dispenser_model_id),
        (
            ::aps_asset_models::asset_models::namespace_id,
            ::aps_asset_models::asset_models::id
        )
    )
)]
#[table_model(
    foreign_key(
        (mill_model_namespace_id, mill_model_id),
        (
            ::aps_asset_models::asset_models::namespace_id,
            ::aps_asset_models::asset_models::id
        )
    )
)]
#[table_model(
    foreign_key(
        (rack_model_namespace_id, rack_model_id),
        (
            ::aps_asset_models::asset_models::namespace_id,
            ::aps_asset_models::asset_models::id
        )
    )
)]
#[table_model(
    foreign_key(
        (sample_model_namespace_id, sample_model_id),
        (
            ::aps_asset_models::asset_models::namespace_id,
            ::aps_asset_models::asset_models::id
        )
    )
)]
#[table_model(
    foreign_key(
        (solvent_model_namespace_id, solvent_model_id),
        (
            ::aps_asset_models::asset_models::namespace_id,
            ::aps_asset_models::asset_models::id
        )
    )
)]
#[table_model(
    foreign_key(
        (vial_model_namespace_id, vial_model_id),
        (
            ::aps_asset_models::asset_models::namespace_id,
            ::aps_asset_models::asset_models::id
        )
    )
)]
#[diesel(table_name = drawing_pose_requests)]
pub struct DrawingPoseRequest {
    /// Namespace this row's identifier lives in.
    #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
    namespace_id: ::rosetta_uuid::Uuid,
    /// Identifier of the request.
    #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
    id: ::rosetta_uuid::Uuid,
    /// Namespace of `organization_id`.
    #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
    organization_namespace_id: ::rosetta_uuid::Uuid,
    /// connetto organization the poses are stored for.
    #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
    organization_id: ::rosetta_uuid::Uuid,
    /// Namespace of `ball_model_id`.
    #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
    ball_model_namespace_id: ::rosetta_uuid::Uuid,
    /// Model of the milling balls.
    #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
    ball_model_id: ::rosetta_uuid::Uuid,
    /// Namespace of `centrifuge_model_id`.
    #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
    centrifuge_model_namespace_id: ::rosetta_uuid::Uuid,
    /// Model of the centrifuge.
    #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
    centrifuge_model_id: ::rosetta_uuid::Uuid,
    /// Namespace of `dispenser_model_id`.
    #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
    dispenser_model_namespace_id: ::rosetta_uuid::Uuid,
    /// Model of the solvent dispenser.
    #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
    dispenser_model_id: ::rosetta_uuid::Uuid,
    /// Namespace of `mill_model_id`.
    #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
    mill_model_namespace_id: ::rosetta_uuid::Uuid,
    /// Model of the ball mill.
    #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
    mill_model_id: ::rosetta_uuid::Uuid,
    /// Namespace of `rack_model_id`.
    #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
    rack_model_namespace_id: ::rosetta_uuid::Uuid,
    /// Model of the vial rack.
    #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
    rack_model_id: ::rosetta_uuid::Uuid,
    /// Namespace of `sample_model_id`.
    #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
    sample_model_namespace_id: ::rosetta_uuid::Uuid,
    /// Model of the milled sample.
    #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
    sample_model_id: ::rosetta_uuid::Uuid,
    /// Namespace of `solvent_model_id`.
    #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
    solvent_model_namespace_id: ::rosetta_uuid::Uuid,
    /// Model of the solvent.
    #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
    solvent_model_id: ::rosetta_uuid::Uuid,
    /// Namespace of `vial_model_id`.
    #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
    vial_model_namespace_id: ::rosetta_uuid::Uuid,
    /// Model of the vial.
    #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
    vial_model_id: ::rosetta_uuid::Uuid,
}
impl DrawingPoseRequest {
    /// Returns the primary key of this row.
    #[inline]
    #[must_use]
    pub fn key(&self) -> DrawingPoseRequestKey {
        DrawingPoseRequestKey { namespace_id: self.namespace_id, id: self.id }
    }
    /// Returns the key of the `organizations` row that foreign key
    /// `drawing_pose_requests (organization_namespace_id, organization_id)
    /// REFERENCES organizations (namespace_id, id)` references.
    #[inline]
    #[must_use]
    pub fn organization_key(&self) -> ::aps_organizations::OrganizationKey {
        ::aps_organizations::OrganizationKey {
            namespace_id: self.organization_namespace_id,
            id: self.organization_id,
        }
    }
    /// Returns the key of the `asset_models` row that foreign key
    /// `drawing_pose_requests (ball_model_namespace_id, ball_model_id)
    /// REFERENCES asset_models (namespace_id, id)` references.
    #[inline]
    #[must_use]
    pub fn ball_model_key(&self) -> ::aps_asset_models::AssetModelKey {
        ::aps_asset_models::AssetModelKey {
            namespace_id: self.ball_model_namespace_id,
            id: self.ball_model_id,
        }
    }
    /// Returns the key of the `asset_models` row that foreign key
    /// `drawing_pose_requests (centrifuge_model_namespace_id,
    /// centrifuge_model_id) REFERENCES asset_models (namespace_id, id)`
    /// references.
    #[inline]
    #[must_use]
    pub fn centrifuge_model_key(&self) -> ::aps_asset_models::AssetModelKey {
        ::aps_asset_models::AssetModelKey {
            namespace_id: self.centrifuge_model_namespace_id,
            id: self.centrifuge_model_id,
        }
    }
    /// Returns the key of the `asset_models` row that foreign key
    /// `drawing_pose_requests (dispenser_model_namespace_id,
    /// dispenser_model_id) REFERENCES asset_models (namespace_id, id)`
    /// references.
    #[inline]
    #[must_use]
    pub fn dispenser_model_key(&self) -> ::aps_asset_models::AssetModelKey {
        ::aps_asset_models::AssetModelKey {
            namespace_id: self.dispenser_model_namespace_id,
            id: self.dispenser_model_id,
        }
    }
    /// Returns the key of the `asset_models` row that foreign key
    /// `drawing_pose_requests (mill_model_namespace_id, mill_model_id)
    /// REFERENCES asset_models (namespace_id, id)` references.
    #[inline]
    #[must_use]
    pub fn mill_model_key(&self) -> ::aps_asset_models::AssetModelKey {
        ::aps_asset_models::AssetModelKey {
            namespace_id: self.mill_model_namespace_id,
            id: self.mill_model_id,
        }
    }
    /// Returns the key of the `asset_models` row that foreign key
    /// `drawing_pose_requests (rack_model_namespace_id, rack_model_id)
    /// REFERENCES asset_models (namespace_id, id)` references.
    #[inline]
    #[must_use]
    pub fn rack_model_key(&self) -> ::aps_asset_models::AssetModelKey {
        ::aps_asset_models::AssetModelKey {
            namespace_id: self.rack_model_namespace_id,
            id: self.rack_model_id,
        }
    }
    /// Returns the key of the `asset_models` row that foreign key
    /// `drawing_pose_requests (sample_model_namespace_id, sample_model_id)
    /// REFERENCES asset_models (namespace_id, id)` references.
    #[inline]
    #[must_use]
    pub fn sample_model_key(&self) -> ::aps_asset_models::AssetModelKey {
        ::aps_asset_models::AssetModelKey {
            namespace_id: self.sample_model_namespace_id,
            id: self.sample_model_id,
        }
    }
    /// Returns the key of the `asset_models` row that foreign key
    /// `drawing_pose_requests (solvent_model_namespace_id, solvent_model_id)
    /// REFERENCES asset_models (namespace_id, id)` references.
    #[inline]
    #[must_use]
    pub fn solvent_model_key(&self) -> ::aps_asset_models::AssetModelKey {
        ::aps_asset_models::AssetModelKey {
            namespace_id: self.solvent_model_namespace_id,
            id: self.solvent_model_id,
        }
    }
    /// Returns the key of the `asset_models` row that foreign key
    /// `drawing_pose_requests (vial_model_namespace_id, vial_model_id)
    /// REFERENCES asset_models (namespace_id, id)` references.
    #[inline]
    #[must_use]
    pub fn vial_model_key(&self) -> ::aps_asset_models::AssetModelKey {
        ::aps_asset_models::AssetModelKey {
            namespace_id: self.vial_model_namespace_id,
            id: self.vial_model_id,
        }
    }
}
/// The primary key of a row of `drawing_pose_requests`.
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
pub struct DrawingPoseRequestKey {
    /// The `namespace_id` column of the key.
    pub namespace_id: ::rosetta_uuid::Uuid,
    /// The `id` column of the key.
    pub id: ::rosetta_uuid::Uuid,
}
/// Sets the primary key of a `drawing_pose_requests` row from one key on its
/// builder.
pub trait SetDrawingPoseRequestKey: Sized {
    /// Sets every column of the primary key from `key`.
    fn key_ref(&mut self, key: DrawingPoseRequestKey) -> &mut Self;
    /// Sets every column of the primary key from `key`.
    #[inline]
    #[must_use]
    fn key(mut self, key: DrawingPoseRequestKey) -> Self {
        self.key_ref(key);
        self
    }
}
impl<T> SetDrawingPoseRequestKey for T
where
    T: ::diesel::associations::HasTable<Table = drawing_pose_requests::table>
        + ::diesel_builders::SetColumn<drawing_pose_requests::namespace_id>
        + ::diesel_builders::SetColumn<drawing_pose_requests::id>,
{
    #[inline]
    fn key_ref(&mut self, key: DrawingPoseRequestKey) -> &mut Self {
        ::diesel_builders::SetColumn::<drawing_pose_requests::namespace_id>::set_column(
            self,
            key.namespace_id,
        );
        ::diesel_builders::SetColumn::<drawing_pose_requests::id>::set_column(self, key.id);
        self
    }
}
impl ::diesel::expression_methods::EqAll<DrawingPoseRequestKey>
    for (drawing_pose_requests::namespace_id, drawing_pose_requests::id)
{
    type Output = <(
        drawing_pose_requests::namespace_id,
        drawing_pose_requests::id,
    ) as ::diesel::expression_methods::EqAll<
        (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
    >>::Output;
    #[inline]
    fn eq_all(self, key: DrawingPoseRequestKey) -> Self::Output {
        ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
    }
}
/// Sets the `organization_namespace_id, organization_id` columns of a
/// `drawing_pose_requests` row from one key on its builder.
pub trait SetDrawingPoseRequestOrganizationKey: Sized {
    /// Sets `organization_namespace_id`, `organization_id` from `key`.
    fn organization_key_ref(&mut self, key: ::aps_organizations::OrganizationKey) -> &mut Self;
    /// Sets `organization_namespace_id`, `organization_id` from `key`.
    #[inline]
    #[must_use]
    fn organization_key(mut self, key: ::aps_organizations::OrganizationKey) -> Self {
        self.organization_key_ref(key);
        self
    }
}
impl<T> SetDrawingPoseRequestOrganizationKey for T
where
    T: ::diesel_builders::SetColumn<drawing_pose_requests::organization_namespace_id>
        + ::diesel_builders::SetColumn<drawing_pose_requests::organization_id>,
{
    #[inline]
    fn organization_key_ref(&mut self, key: ::aps_organizations::OrganizationKey) -> &mut Self {
        ::diesel_builders::SetColumn::<
            drawing_pose_requests::organization_namespace_id,
        >::set_column(self, key.namespace_id);
        ::diesel_builders::SetColumn::<drawing_pose_requests::organization_id>::set_column(
            self, key.id,
        );
        self
    }
}
/// Sets the `ball_model_namespace_id, ball_model_id` columns of a
/// `drawing_pose_requests` row from one key on its builder.
pub trait SetDrawingPoseRequestBallModelKey: Sized {
    /// Sets `ball_model_namespace_id`, `ball_model_id` from `key`.
    fn ball_model_key_ref(&mut self, key: ::aps_asset_models::AssetModelKey) -> &mut Self;
    /// Sets `ball_model_namespace_id`, `ball_model_id` from `key`.
    #[inline]
    #[must_use]
    fn ball_model_key(mut self, key: ::aps_asset_models::AssetModelKey) -> Self {
        self.ball_model_key_ref(key);
        self
    }
}
impl<T> SetDrawingPoseRequestBallModelKey for T
where
    T: ::diesel_builders::SetColumn<drawing_pose_requests::ball_model_namespace_id>
        + ::diesel_builders::SetColumn<drawing_pose_requests::ball_model_id>,
{
    #[inline]
    fn ball_model_key_ref(&mut self, key: ::aps_asset_models::AssetModelKey) -> &mut Self {
        ::diesel_builders::SetColumn::<drawing_pose_requests::ball_model_namespace_id>::set_column(
            self,
            key.namespace_id,
        );
        ::diesel_builders::SetColumn::<drawing_pose_requests::ball_model_id>::set_column(
            self, key.id,
        );
        self
    }
}
/// Sets the `centrifuge_model_namespace_id, centrifuge_model_id` columns of a
/// `drawing_pose_requests` row from one key on its builder.
pub trait SetDrawingPoseRequestCentrifugeModelKey: Sized {
    /// Sets `centrifuge_model_namespace_id`, `centrifuge_model_id` from `key`.
    fn centrifuge_model_key_ref(&mut self, key: ::aps_asset_models::AssetModelKey) -> &mut Self;
    /// Sets `centrifuge_model_namespace_id`, `centrifuge_model_id` from `key`.
    #[inline]
    #[must_use]
    fn centrifuge_model_key(mut self, key: ::aps_asset_models::AssetModelKey) -> Self {
        self.centrifuge_model_key_ref(key);
        self
    }
}
impl<T> SetDrawingPoseRequestCentrifugeModelKey for T
where
    T: ::diesel_builders::SetColumn<drawing_pose_requests::centrifuge_model_namespace_id>
        + ::diesel_builders::SetColumn<drawing_pose_requests::centrifuge_model_id>,
{
    #[inline]
    fn centrifuge_model_key_ref(&mut self, key: ::aps_asset_models::AssetModelKey) -> &mut Self {
        ::diesel_builders::SetColumn::<
            drawing_pose_requests::centrifuge_model_namespace_id,
        >::set_column(self, key.namespace_id);
        ::diesel_builders::SetColumn::<drawing_pose_requests::centrifuge_model_id>::set_column(
            self, key.id,
        );
        self
    }
}
/// Sets the `dispenser_model_namespace_id, dispenser_model_id` columns of a
/// `drawing_pose_requests` row from one key on its builder.
pub trait SetDrawingPoseRequestDispenserModelKey: Sized {
    /// Sets `dispenser_model_namespace_id`, `dispenser_model_id` from `key`.
    fn dispenser_model_key_ref(&mut self, key: ::aps_asset_models::AssetModelKey) -> &mut Self;
    /// Sets `dispenser_model_namespace_id`, `dispenser_model_id` from `key`.
    #[inline]
    #[must_use]
    fn dispenser_model_key(mut self, key: ::aps_asset_models::AssetModelKey) -> Self {
        self.dispenser_model_key_ref(key);
        self
    }
}
impl<T> SetDrawingPoseRequestDispenserModelKey for T
where
    T: ::diesel_builders::SetColumn<drawing_pose_requests::dispenser_model_namespace_id>
        + ::diesel_builders::SetColumn<drawing_pose_requests::dispenser_model_id>,
{
    #[inline]
    fn dispenser_model_key_ref(&mut self, key: ::aps_asset_models::AssetModelKey) -> &mut Self {
        ::diesel_builders::SetColumn::<
            drawing_pose_requests::dispenser_model_namespace_id,
        >::set_column(self, key.namespace_id);
        ::diesel_builders::SetColumn::<drawing_pose_requests::dispenser_model_id>::set_column(
            self, key.id,
        );
        self
    }
}
/// Sets the `mill_model_namespace_id, mill_model_id` columns of a
/// `drawing_pose_requests` row from one key on its builder.
pub trait SetDrawingPoseRequestMillModelKey: Sized {
    /// Sets `mill_model_namespace_id`, `mill_model_id` from `key`.
    fn mill_model_key_ref(&mut self, key: ::aps_asset_models::AssetModelKey) -> &mut Self;
    /// Sets `mill_model_namespace_id`, `mill_model_id` from `key`.
    #[inline]
    #[must_use]
    fn mill_model_key(mut self, key: ::aps_asset_models::AssetModelKey) -> Self {
        self.mill_model_key_ref(key);
        self
    }
}
impl<T> SetDrawingPoseRequestMillModelKey for T
where
    T: ::diesel_builders::SetColumn<drawing_pose_requests::mill_model_namespace_id>
        + ::diesel_builders::SetColumn<drawing_pose_requests::mill_model_id>,
{
    #[inline]
    fn mill_model_key_ref(&mut self, key: ::aps_asset_models::AssetModelKey) -> &mut Self {
        ::diesel_builders::SetColumn::<drawing_pose_requests::mill_model_namespace_id>::set_column(
            self,
            key.namespace_id,
        );
        ::diesel_builders::SetColumn::<drawing_pose_requests::mill_model_id>::set_column(
            self, key.id,
        );
        self
    }
}
/// Sets the `rack_model_namespace_id, rack_model_id` columns of a
/// `drawing_pose_requests` row from one key on its builder.
pub trait SetDrawingPoseRequestRackModelKey: Sized {
    /// Sets `rack_model_namespace_id`, `rack_model_id` from `key`.
    fn rack_model_key_ref(&mut self, key: ::aps_asset_models::AssetModelKey) -> &mut Self;
    /// Sets `rack_model_namespace_id`, `rack_model_id` from `key`.
    #[inline]
    #[must_use]
    fn rack_model_key(mut self, key: ::aps_asset_models::AssetModelKey) -> Self {
        self.rack_model_key_ref(key);
        self
    }
}
impl<T> SetDrawingPoseRequestRackModelKey for T
where
    T: ::diesel_builders::SetColumn<drawing_pose_requests::rack_model_namespace_id>
        + ::diesel_builders::SetColumn<drawing_pose_requests::rack_model_id>,
{
    #[inline]
    fn rack_model_key_ref(&mut self, key: ::aps_asset_models::AssetModelKey) -> &mut Self {
        ::diesel_builders::SetColumn::<drawing_pose_requests::rack_model_namespace_id>::set_column(
            self,
            key.namespace_id,
        );
        ::diesel_builders::SetColumn::<drawing_pose_requests::rack_model_id>::set_column(
            self, key.id,
        );
        self
    }
}
/// Sets the `sample_model_namespace_id, sample_model_id` columns of a
/// `drawing_pose_requests` row from one key on its builder.
pub trait SetDrawingPoseRequestSampleModelKey: Sized {
    /// Sets `sample_model_namespace_id`, `sample_model_id` from `key`.
    fn sample_model_key_ref(&mut self, key: ::aps_asset_models::AssetModelKey) -> &mut Self;
    /// Sets `sample_model_namespace_id`, `sample_model_id` from `key`.
    #[inline]
    #[must_use]
    fn sample_model_key(mut self, key: ::aps_asset_models::AssetModelKey) -> Self {
        self.sample_model_key_ref(key);
        self
    }
}
impl<T> SetDrawingPoseRequestSampleModelKey for T
where
    T: ::diesel_builders::SetColumn<drawing_pose_requests::sample_model_namespace_id>
        + ::diesel_builders::SetColumn<drawing_pose_requests::sample_model_id>,
{
    #[inline]
    fn sample_model_key_ref(&mut self, key: ::aps_asset_models::AssetModelKey) -> &mut Self {
        ::diesel_builders::SetColumn::<
            drawing_pose_requests::sample_model_namespace_id,
        >::set_column(self, key.namespace_id);
        ::diesel_builders::SetColumn::<drawing_pose_requests::sample_model_id>::set_column(
            self, key.id,
        );
        self
    }
}
/// Sets the `solvent_model_namespace_id, solvent_model_id` columns of a
/// `drawing_pose_requests` row from one key on its builder.
pub trait SetDrawingPoseRequestSolventModelKey: Sized {
    /// Sets `solvent_model_namespace_id`, `solvent_model_id` from `key`.
    fn solvent_model_key_ref(&mut self, key: ::aps_asset_models::AssetModelKey) -> &mut Self;
    /// Sets `solvent_model_namespace_id`, `solvent_model_id` from `key`.
    #[inline]
    #[must_use]
    fn solvent_model_key(mut self, key: ::aps_asset_models::AssetModelKey) -> Self {
        self.solvent_model_key_ref(key);
        self
    }
}
impl<T> SetDrawingPoseRequestSolventModelKey for T
where
    T: ::diesel_builders::SetColumn<drawing_pose_requests::solvent_model_namespace_id>
        + ::diesel_builders::SetColumn<drawing_pose_requests::solvent_model_id>,
{
    #[inline]
    fn solvent_model_key_ref(&mut self, key: ::aps_asset_models::AssetModelKey) -> &mut Self {
        ::diesel_builders::SetColumn::<
            drawing_pose_requests::solvent_model_namespace_id,
        >::set_column(self, key.namespace_id);
        ::diesel_builders::SetColumn::<drawing_pose_requests::solvent_model_id>::set_column(
            self, key.id,
        );
        self
    }
}
/// Sets the `vial_model_namespace_id, vial_model_id` columns of a
/// `drawing_pose_requests` row from one key on its builder.
pub trait SetDrawingPoseRequestVialModelKey: Sized {
    /// Sets `vial_model_namespace_id`, `vial_model_id` from `key`.
    fn vial_model_key_ref(&mut self, key: ::aps_asset_models::AssetModelKey) -> &mut Self;
    /// Sets `vial_model_namespace_id`, `vial_model_id` from `key`.
    #[inline]
    #[must_use]
    fn vial_model_key(mut self, key: ::aps_asset_models::AssetModelKey) -> Self {
        self.vial_model_key_ref(key);
        self
    }
}
impl<T> SetDrawingPoseRequestVialModelKey for T
where
    T: ::diesel_builders::SetColumn<drawing_pose_requests::vial_model_namespace_id>
        + ::diesel_builders::SetColumn<drawing_pose_requests::vial_model_id>,
{
    #[inline]
    fn vial_model_key_ref(&mut self, key: ::aps_asset_models::AssetModelKey) -> &mut Self {
        ::diesel_builders::SetColumn::<drawing_pose_requests::vial_model_namespace_id>::set_column(
            self,
            key.namespace_id,
        );
        ::diesel_builders::SetColumn::<drawing_pose_requests::vial_model_id>::set_column(
            self, key.id,
        );
        self
    }
}
::diesel::allow_tables_to_appear_in_same_query!(
    drawing_pose_requests,
    ::aps_asset_models::asset_models
);
::diesel::allow_tables_to_appear_in_same_query!(
    drawing_pose_requests,
    ::aps_organizations::organizations
);
