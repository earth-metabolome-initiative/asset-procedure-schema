#![allow(ambiguous_glob_reexports, reason = "TableModel trait names can collide across tables")]
extern crate self as aps_organizations;
pub mod drawing_poses_model {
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
    /// Where the balls, the powder and the pellet lie at the end of each lab
    /// scene, computed once per organization for everything the scenes read. A
    /// row never changes, and a deleted one can be computed again.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(organization_namespace_id, organization_id, inputs_digest))]
    #[table_model(
        foreign_key(
            (organization_namespace_id, organization_id),
            (
                ::aps_organizations::organizations::namespace_id,
                ::aps_organizations::organizations::id
            )
        )
    )]
    #[diesel(table_name = drawing_poses)]
    pub struct DrawingPose {
        /// Namespace of `organization_id`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// connetto organization whose members read the poses.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// SHA-256 of everything the poses depend on, as `aps-animations`
        /// computes it.
        inputs_digest: Vec<u8>,
        /// The `Poses` of `aps-animations` as JSON, at most 64 KiB.
        record: String,
    }
    impl ::diesel_builders::ValidateColumn<drawing_poses::inputs_digest>
        for <drawing_poses::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(inputs_digest: &Vec<u8>) -> Result<(), Self::Error> {
            use diesel::Column;
            if inputs_digest.len() != 32usize {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::drawing_poses::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::drawing_poses::inputs_digest::NAME],
                    "octet_length(inputs_digest) = 32",
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateColumn<drawing_poses::record>
        for <drawing_poses::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(record: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if record.as_str().len() > 65536usize {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::drawing_poses::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::drawing_poses::record::NAME],
                    "octet_length(record) <= 65536",
                ));
            }
            if ::serde_json::from_str::<::serde::de::IgnoredAny>(record.as_str()).is_err() {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::drawing_poses::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::drawing_poses::record::NAME],
                    "record IS JSON",
                ));
            }
            Ok(())
        }
    }
    impl DrawingPose {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> DrawingPoseKey {
            DrawingPoseKey {
                organization_namespace_id: self.organization_namespace_id,
                organization_id: self.organization_id,
                inputs_digest: self.inputs_digest.clone(),
            }
        }
        /// Returns the key of the `organizations` row that foreign key
        /// `drawing_poses (organization_namespace_id, organization_id)
        /// REFERENCES organizations (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn organization_key(&self) -> ::aps_organizations::OrganizationKey {
            ::aps_organizations::OrganizationKey {
                namespace_id: self.organization_namespace_id,
                id: self.organization_id,
            }
        }
    }
    /// The primary key of a row of `drawing_poses`.
    #[derive(
        Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq, ::serde::Serialize, ::serde::Deserialize,
    )]
    pub struct DrawingPoseKey {
        /// The `organization_namespace_id` column of the key.
        pub organization_namespace_id: ::rosetta_uuid::Uuid,
        /// The `organization_id` column of the key.
        pub organization_id: ::rosetta_uuid::Uuid,
        /// The `inputs_digest` column of the key.
        pub inputs_digest: Vec<u8>,
    }
    /// Sets the primary key of a `drawing_poses` row from one key on its
    /// builder.
    pub trait SetDrawingPoseKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: DrawingPoseKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: DrawingPoseKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetDrawingPoseKey for T
    where
        T: ::diesel::associations::HasTable<Table = drawing_poses::table>
            + ::diesel_builders::SetColumn<drawing_poses::organization_namespace_id>
            + ::diesel_builders::SetColumn<drawing_poses::organization_id>
            + ::diesel_builders::SetColumn<drawing_poses::inputs_digest>,
    {
        #[inline]
        fn key_ref(&mut self, key: DrawingPoseKey) -> &mut Self {
            ::diesel_builders::SetColumn::<drawing_poses::organization_namespace_id>::set_column(
                self,
                key.organization_namespace_id,
            );
            ::diesel_builders::SetColumn::<drawing_poses::organization_id>::set_column(
                self,
                key.organization_id,
            );
            ::diesel_builders::SetColumn::<drawing_poses::inputs_digest>::set_column(
                self,
                key.inputs_digest,
            );
            self
        }
    }
    impl ::diesel::expression_methods::EqAll<DrawingPoseKey>
        for (
            drawing_poses::organization_namespace_id,
            drawing_poses::organization_id,
            drawing_poses::inputs_digest,
        )
    {
        type Output = <(
            drawing_poses::organization_namespace_id,
            drawing_poses::organization_id,
            drawing_poses::inputs_digest,
        ) as ::diesel::expression_methods::EqAll<(
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            Vec<u8>,
        )>>::Output;
        #[inline]
        fn eq_all(self, key: DrawingPoseKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(
                self,
                (key.organization_namespace_id, key.organization_id, key.inputs_digest),
            )
        }
    }
    /// Sets the `organization_namespace_id, organization_id` columns of a
    /// `drawing_poses` row from one key on its builder.
    pub trait SetDrawingPoseOrganizationKey: Sized {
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
    impl<T> SetDrawingPoseOrganizationKey for T
    where
        T: ::diesel_builders::SetColumn<drawing_poses::organization_namespace_id>
            + ::diesel_builders::SetColumn<drawing_poses::organization_id>,
    {
        #[inline]
        fn organization_key_ref(&mut self, key: ::aps_organizations::OrganizationKey) -> &mut Self {
            ::diesel_builders::SetColumn::<drawing_poses::organization_namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<drawing_poses::organization_id>::set_column(
                self, key.id,
            );
            self
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        drawing_poses,
        ::aps_organizations::organizations
    );
}
pub use drawing_poses_model::*;
pub mod grantees_model {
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
        ::diesel::Associations,
        ::diesel_builders::prelude::TableModel,
    )]
    /// The two audiences hold the reserved namespace, which no client creates
    /// in.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(belongs_to(aps_users::Namespace, foreign_key = namespace_id))]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(foreign_key((namespace_id), (::aps_users::namespaces::id)))]
    #[diesel(table_name = grantees)]
    pub struct Grantee {
        /// Namespace containing the grantee identity.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Grantee identifier within its namespace.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Principal category excluding individual users.
        #[diesel(sql_type = ::aps_authz_grantee_kind::sql_types::GranteeKind)]
        kind: ::aps_authz_grantee_kind::GranteeKind,
    }
    ::diesel_builders::prelude::unique_index!(grantees::namespace_id, grantees::id, grantees::kind);
    impl ::diesel_builders::ValidateColumn<grantees::kind>
        for <grantees::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(
            kind: &::aps_authz_grantee_kind::GranteeKind,
        ) -> Result<(), Self::Error> {
            use diesel::Column;
            if *kind == ::aps_authz_grantee_kind::GranteeKind::User {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::grantees::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::grantees::kind::NAME],
                    "kind <> 'user'::authz.grantee_kind",
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<grantees::table>
        for <grantees::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(namespace_id), Some(kind)) = (
                <Self as diesel_builders::MayGetColumn<grantees::namespace_id>>::may_get_column_ref(
                    self,
                ),
                <Self as diesel_builders::MayGetColumn<grantees::kind>>::may_get_column_ref(self),
            ) && ((*kind == ::aps_authz_grantee_kind::GranteeKind::Everyone)
                || (*kind == ::aps_authz_grantee_kind::GranteeKind::SignedIn))
                != (*namespace_id
                    == ::rosetta_uuid::Uuid::from([
                        0xbc, 0x3c, 0xf2, 0xe2, 0x76, 0x8c, 0x4a, 0xf9, 0xbf, 0x86, 0x65, 0xf2,
                        0x33, 0x78, 0xa2, 0x12,
                    ]))
            {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::grantees::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::grantees::kind::NAME, crate::grantees::namespace_id::NAME],
                    "(kind = ANY(ARRAY['everyone'::authz.grantee_kind, 'signed_in'::authz.grantee_kind])) = (namespace_id = 'bc3cf2e2-768c-4af9-bf86-65f23378a212'::UUID)",
                ));
            }
            Ok(())
        }
    }
    impl Grantee {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> GranteeKey {
            GranteeKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `grantees`.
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
    pub struct GranteeKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `grantees` row from one key on its builder.
    pub trait SetGranteeKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: GranteeKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: GranteeKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetGranteeKey for T
    where
        T: ::diesel::associations::HasTable<Table = grantees::table>
            + ::diesel_builders::SetColumn<grantees::namespace_id>
            + ::diesel_builders::SetColumn<grantees::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: GranteeKey) -> &mut Self {
            ::diesel_builders::SetColumn::<grantees::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<grantees::id>::set_column(self, key.id);
            self
        }
    }
    impl ::diesel::expression_methods::EqAll<GranteeKey> for (grantees::namespace_id, grantees::id) {
        type Output =
            <(grantees::namespace_id, grantees::id) as ::diesel::expression_methods::EqAll<(
                ::rosetta_uuid::Uuid,
                ::rosetta_uuid::Uuid,
            )>>::Output;
        #[inline]
        fn eq_all(self, key: GranteeKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(grantees, ::aps_users::namespaces);
}
pub use grantees_model::*;
pub mod invitations_model {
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
    /// Email invitations to join an organization.
    #[table_model(error = ::validation_errors::ValidationError)]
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
    #[diesel(table_name = invitations)]
    pub struct Invitation {
        /// Namespace containing the invitation.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Invitation identifier within its namespace.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Namespace of the organization offering membership.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the organization offering membership.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Lowercase recipient email address, limited to 320 characters.
        email: String,
        /// Time after which the invitation cannot be accepted.
        #[infallible]
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        expires_at: ::rosetta_utc::TimestampUTC,
        /// Identity of the user who issued the invitation.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        invited_by_id: ::rosetta_uuid::Uuid,
        /// Identity of the accepting user, absent until acceptance.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        accepted_by_id: Option<::rosetta_uuid::Uuid>,
    }
    ::diesel_builders::prelude::unique_index!(
        invitations::organization_namespace_id,
        invitations::organization_id,
        invitations::namespace_id,
        invitations::id
    );
    impl ::diesel_builders::ValidateColumn<invitations::email>
        for <invitations::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(email: &String) -> Result<(), Self::Error> {
            use diesel::Column;
            if email.chars().count() > 320usize {
                return Err(::validation_errors::ValidationError::exceeds_max_length(
                    <crate::invitations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    crate::invitations::email::NAME,
                    320usize,
                ));
            }
            if !({
                let text = email.as_str();
                'like: {
                    let mut rest = text.chars();
                    loop {
                        let mut candidate = rest.clone();
                        if candidate.next().is_some()
                            && candidate.next() == Some('@')
                            && candidate.next().is_some()
                        {
                            break 'like true;
                        }
                        if rest.next().is_none() {
                            break 'like false;
                        }
                    }
                }
            }) {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::invitations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::invitations::email::NAME],
                    "email ~~ '%_@_%'::TEXT",
                ));
            }
            if email.as_str() != email.as_str().to_lowercase().as_str() {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::invitations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::invitations::email::NAME],
                    "email = lower(email)",
                ));
            }
            Ok(())
        }
    }
    impl Invitation {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> InvitationKey {
            InvitationKey { namespace_id: self.namespace_id, id: self.id }
        }
        /// Returns the key of the `organizations` row that foreign key
        /// `invitations (organization_namespace_id, organization_id) REFERENCES
        /// organizations (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn organization_key(&self) -> ::aps_organizations::OrganizationKey {
            ::aps_organizations::OrganizationKey {
                namespace_id: self.organization_namespace_id,
                id: self.organization_id,
            }
        }
    }
    /// The primary key of a row of `invitations`.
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
    pub struct InvitationKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `invitations` row from one key on its builder.
    pub trait SetInvitationKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: InvitationKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: InvitationKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetInvitationKey for T
    where
        T: ::diesel::associations::HasTable<Table = invitations::table>
            + ::diesel_builders::SetColumn<invitations::namespace_id>
            + ::diesel_builders::SetColumn<invitations::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: InvitationKey) -> &mut Self {
            ::diesel_builders::SetColumn::<invitations::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<invitations::id>::set_column(self, key.id);
            self
        }
    }
    impl ::diesel::expression_methods::EqAll<InvitationKey>
        for (invitations::namespace_id, invitations::id)
    {
        type Output =
            <(invitations::namespace_id, invitations::id) as ::diesel::expression_methods::EqAll<
                (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
            >>::Output;
        #[inline]
        fn eq_all(self, key: InvitationKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Sets the `organization_namespace_id, organization_id` columns of a
    /// `invitations` row from one key on its builder.
    pub trait SetInvitationOrganizationKey: Sized {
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
    impl<T> SetInvitationOrganizationKey for T
    where
        T: ::diesel_builders::SetColumn<invitations::organization_namespace_id>
            + ::diesel_builders::SetColumn<invitations::organization_id>,
    {
        #[inline]
        fn organization_key_ref(&mut self, key: ::aps_organizations::OrganizationKey) -> &mut Self {
            ::diesel_builders::SetColumn::<invitations::organization_namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<invitations::organization_id>::set_column(self, key.id);
            self
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        invitations,
        ::aps_organizations::organizations
    );
}
pub use invitations_model::*;
pub mod memberships_model {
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
        ::diesel::Associations,
        ::diesel_builders::prelude::TableModel,
    )]
    /// User membership and activation state within each organization.
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
    #[diesel(belongs_to(aps_users::User, foreign_key = user_id))]
    #[diesel(primary_key(organization_namespace_id, organization_id, user_id))]
    #[table_model(
        foreign_key(
            (organization_namespace_id, organization_id),
            (
                ::aps_organizations::organizations::namespace_id,
                ::aps_organizations::organizations::id
            )
        )
    )]
    #[table_model(foreign_key((user_id), (::aps_users::users::id)))]
    #[diesel(table_name = memberships)]
    pub struct Membership {
        /// Namespace of the organization the user belongs to.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the organization the user belongs to.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Identity of the member user.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        user_id: ::rosetta_uuid::Uuid,
        /// Membership status, either `active` or `deactivated`.
        #[infallible]
        #[diesel(sql_type = ::aps_authz_membership_state::sql_types::MembershipState)]
        state: ::aps_authz_membership_state::MembershipState,
        /// Namespace of the invitation associated with this membership, when
        /// present.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        invitation_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Identifier of the invitation associated with this membership, when
        /// present.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        invitation_id: Option<::rosetta_uuid::Uuid>,
    }
    ::diesel_builders::prelude::unique_index!(
        memberships::invitation_namespace_id,
        memberships::invitation_id
    );
    impl ::diesel_builders::ValidateRecord<memberships::table>
        for <memberships::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(invitation_namespace_id), Some(invitation_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    memberships::invitation_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    memberships::invitation_id,
                >>::may_get_column_ref(self),
            ) && (*invitation_namespace_id).is_none() != (*invitation_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::memberships::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::memberships::invitation_namespace_id::NAME,
                            crate::memberships::invitation_id::NAME,
                        ],
                        "(invitation_namespace_id IS NULL) = (invitation_id IS NULL)",
                    ),
                );
            }
            Ok(())
        }
    }
    impl Membership {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> MembershipKey {
            MembershipKey {
                organization_namespace_id: self.organization_namespace_id,
                organization_id: self.organization_id,
                user_id: self.user_id,
            }
        }
        /// Returns the key of the `organizations` row that foreign key
        /// `memberships (organization_namespace_id, organization_id) REFERENCES
        /// organizations (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn organization_key(&self) -> ::aps_organizations::OrganizationKey {
            ::aps_organizations::OrganizationKey {
                namespace_id: self.organization_namespace_id,
                id: self.organization_id,
            }
        }
    }
    /// The primary key of a row of `memberships`.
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
    pub struct MembershipKey {
        /// The `organization_namespace_id` column of the key.
        pub organization_namespace_id: ::rosetta_uuid::Uuid,
        /// The `organization_id` column of the key.
        pub organization_id: ::rosetta_uuid::Uuid,
        /// The `user_id` column of the key.
        pub user_id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `memberships` row from one key on its builder.
    pub trait SetMembershipKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: MembershipKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: MembershipKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetMembershipKey for T
    where
        T: ::diesel::associations::HasTable<Table = memberships::table>
            + ::diesel_builders::SetColumn<memberships::organization_namespace_id>
            + ::diesel_builders::SetColumn<memberships::organization_id>
            + ::diesel_builders::SetColumn<memberships::user_id>,
    {
        #[inline]
        fn key_ref(&mut self, key: MembershipKey) -> &mut Self {
            ::diesel_builders::SetColumn::<memberships::organization_namespace_id>::set_column(
                self,
                key.organization_namespace_id,
            );
            ::diesel_builders::SetColumn::<memberships::organization_id>::set_column(
                self,
                key.organization_id,
            );
            ::diesel_builders::SetColumn::<memberships::user_id>::set_column(self, key.user_id);
            self
        }
    }
    impl ::diesel::expression_methods::EqAll<MembershipKey>
        for (
            memberships::organization_namespace_id,
            memberships::organization_id,
            memberships::user_id,
        )
    {
        type Output = <(
            memberships::organization_namespace_id,
            memberships::organization_id,
            memberships::user_id,
        ) as ::diesel::expression_methods::EqAll<(
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
        )>>::Output;
        #[inline]
        fn eq_all(self, key: MembershipKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(
                self,
                (key.organization_namespace_id, key.organization_id, key.user_id),
            )
        }
    }
    /// Sets the `organization_namespace_id, organization_id` columns of a
    /// `memberships` row from one key on its builder.
    pub trait SetMembershipOrganizationKey: Sized {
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
    impl<T> SetMembershipOrganizationKey for T
    where
        T: ::diesel_builders::SetColumn<memberships::organization_namespace_id>
            + ::diesel_builders::SetColumn<memberships::organization_id>,
    {
        #[inline]
        fn organization_key_ref(&mut self, key: ::aps_organizations::OrganizationKey) -> &mut Self {
            ::diesel_builders::SetColumn::<memberships::organization_namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<memberships::organization_id>::set_column(self, key.id);
            self
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(
        memberships,
        ::aps_organizations::organizations
    );
    ::diesel::allow_tables_to_appear_in_same_query!(memberships, ::aps_users::users);
}
pub use memberships_model::*;
pub mod organizations_model {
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
    /// Organization identities that scope memberships, resources and
    /// applications.
    #[table_model(ancestors(aps_organizations::grantees))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[diesel(primary_key(namespace_id, id))]
    #[table_model(default(
        aps_organizations::grantees::kind,
        ::aps_authz_grantee_kind::GranteeKind::Organization
    ))]
    #[diesel(table_name = organizations)]
    pub struct Organization {
        /// Namespace containing the organization grantee.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Organization identifier within its namespace.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Constant `organization` discriminator for the grantee reference.
        #[same_as(aps_organizations::grantees::kind)]
        #[table_model(database_default)]
        #[diesel(sql_type = ::aps_authz_grantee_kind::sql_types::GranteeKind)]
        kind: ::aps_authz_grantee_kind::GranteeKind,
        /// Identity of the user who created the organization.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        created_by_id: ::rosetta_uuid::Uuid,
        /// The founder membership writes the admin grant that stamps
        /// `founded_at`.
        #[infallible]
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        founded_at: Option<::rosetta_utc::TimestampUTC>,
    }
    impl ::diesel_builders::ValidateColumn<organizations::kind>
        for <organizations::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(
            kind: &::aps_authz_grantee_kind::GranteeKind,
        ) -> Result<(), Self::Error> {
            use diesel::Column;
            if *kind != ::aps_authz_grantee_kind::GranteeKind::Organization {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::organizations::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::organizations::kind::NAME],
                    "kind = 'organization'::authz.grantee_kind",
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::grantees::namespace_id> for Organization {
        fn get_column_ref(
            &self,
        ) -> &<organizations::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::grantees::id> for Organization {
        fn get_column_ref(
            &self,
        ) -> &<organizations::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl Organization {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> OrganizationKey {
            OrganizationKey { namespace_id: self.namespace_id, id: self.id }
        }
    }
    /// The primary key of a row of `organizations`.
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
    pub struct OrganizationKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `organizations` row from one key on its
    /// builder.
    pub trait SetOrganizationKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: OrganizationKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: OrganizationKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetOrganizationKey for T
    where
        T: ::diesel::associations::HasTable<Table = organizations::table>
            + ::diesel_builders::SetColumn<organizations::namespace_id>
            + ::diesel_builders::SetColumn<organizations::id>
            + ::diesel_builders::SetColumn<::aps_organizations::grantees::namespace_id>
            + ::diesel_builders::SetColumn<::aps_organizations::grantees::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: OrganizationKey) -> &mut Self {
            ::diesel_builders::SetColumn::<organizations::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<organizations::id>::set_column(self, key.id);
            ::diesel_builders::SetColumn::<::aps_organizations::grantees::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<::aps_organizations::grantees::id>::set_column(
                self, key.id,
            );
            self
        }
    }
    impl From<OrganizationKey> for ::aps_organizations::GranteeKey {
        #[inline]
        fn from(key: OrganizationKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<OrganizationKey>
        for (organizations::namespace_id, organizations::id)
    {
        type Output = <(
            organizations::namespace_id,
            organizations::id,
        ) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: OrganizationKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(organizations, ::aps_organizations::grantees);
}
pub use organizations_model::*;
pub mod share_links_model {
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
    /// Revocable share-link identities used as grant recipients.
    #[table_model(ancestors(aps_organizations::grantees))]
    #[table_model(error = ::validation_errors::ValidationError)]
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
    #[table_model(default(
        aps_organizations::grantees::kind,
        ::aps_authz_grantee_kind::GranteeKind::Link
    ))]
    #[diesel(table_name = share_links)]
    pub struct ShareLink {
        /// Namespace containing the share-link grantee.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Share-link identifier within its namespace.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Generated `link` discriminator for the grantee reference.
        #[table_model(generated)]
        #[diesel(sql_type = ::aps_authz_grantee_kind::sql_types::GranteeKind)]
        kind: ::aps_authz_grantee_kind::GranteeKind,
        /// Namespace of the organization containing the share link.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the organization containing the share link.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Link expiration time, absent for a link without an expiration.
        #[infallible]
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        expires_at: Option<::rosetta_utc::TimestampUTC>,
        /// Time of link revocation, absent while unrevoked.
        #[infallible]
        #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
        revoked_at: Option<::rosetta_utc::TimestampUTC>,
        /// Identity of the user who created the share link.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        created_by_id: ::rosetta_uuid::Uuid,
    }
    impl ::diesel_builders::GetColumn<aps_organizations::grantees::namespace_id> for ShareLink {
        fn get_column_ref(
            &self,
        ) -> &<share_links::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::grantees::id> for ShareLink {
        fn get_column_ref(
            &self,
        ) -> &<share_links::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl ShareLink {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> ShareLinkKey {
            ShareLinkKey { namespace_id: self.namespace_id, id: self.id }
        }
        /// Returns the key of the `organizations` row that foreign key
        /// `share_links (organization_namespace_id, organization_id) REFERENCES
        /// organizations (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn organization_key(&self) -> ::aps_organizations::OrganizationKey {
            ::aps_organizations::OrganizationKey {
                namespace_id: self.organization_namespace_id,
                id: self.organization_id,
            }
        }
    }
    /// The primary key of a row of `share_links`.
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
    pub struct ShareLinkKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `share_links` row from one key on its builder.
    pub trait SetShareLinkKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: ShareLinkKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: ShareLinkKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetShareLinkKey for T
    where
        T: ::diesel::associations::HasTable<Table = share_links::table>
            + ::diesel_builders::SetColumn<share_links::namespace_id>
            + ::diesel_builders::SetColumn<share_links::id>
            + ::diesel_builders::SetColumn<::aps_organizations::grantees::namespace_id>
            + ::diesel_builders::SetColumn<::aps_organizations::grantees::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: ShareLinkKey) -> &mut Self {
            ::diesel_builders::SetColumn::<share_links::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<share_links::id>::set_column(self, key.id);
            ::diesel_builders::SetColumn::<::aps_organizations::grantees::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<::aps_organizations::grantees::id>::set_column(
                self, key.id,
            );
            self
        }
    }
    impl From<ShareLinkKey> for ::aps_organizations::GranteeKey {
        #[inline]
        fn from(key: ShareLinkKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<ShareLinkKey>
        for (share_links::namespace_id, share_links::id)
    {
        type Output =
            <(share_links::namespace_id, share_links::id) as ::diesel::expression_methods::EqAll<
                (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
            >>::Output;
        #[inline]
        fn eq_all(self, key: ShareLinkKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Sets the `organization_namespace_id, organization_id` columns of a
    /// `share_links` row from one key on its builder.
    pub trait SetShareLinkOrganizationKey: Sized {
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
    impl<T> SetShareLinkOrganizationKey for T
    where
        T: ::diesel_builders::SetColumn<share_links::organization_namespace_id>
            + ::diesel_builders::SetColumn<share_links::organization_id>,
    {
        #[inline]
        fn organization_key_ref(&mut self, key: ::aps_organizations::OrganizationKey) -> &mut Self {
            ::diesel_builders::SetColumn::<share_links::organization_namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<share_links::organization_id>::set_column(self, key.id);
            self
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(share_links, ::aps_organizations::grantees);
    ::diesel::allow_tables_to_appear_in_same_query!(
        share_links,
        ::aps_organizations::organizations
    );
}
pub use share_links_model::*;
pub mod team_members_model {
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
    /// Organization members assigned a role in a team.
    #[diesel(primary_key(team_namespace_id, team_id, user_id))]
    #[table_model(
        foreign_key(
            (organization_namespace_id, organization_id, team_namespace_id, team_id),
            (
                ::aps_organizations::teams::organization_namespace_id,
                ::aps_organizations::teams::organization_id,
                ::aps_organizations::teams::namespace_id,
                ::aps_organizations::teams::id
            )
        )
    )]
    #[table_model(
        foreign_key(
            (organization_namespace_id, organization_id, user_id),
            (
                ::aps_organizations::memberships::organization_namespace_id,
                ::aps_organizations::memberships::organization_id,
                ::aps_organizations::memberships::user_id
            )
        )
    )]
    #[diesel(table_name = team_members)]
    pub struct TeamMember {
        /// Namespace of the team receiving the member.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        team_namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the team receiving the member.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        team_id: ::rosetta_uuid::Uuid,
        /// Namespace of the organization shared by the team and membership.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the organization shared by the team and membership.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Identity of the organization member assigned to the team.
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        user_id: ::rosetta_uuid::Uuid,
        /// Team privilege level, either `member` or `admin`.
        #[diesel(sql_type = ::aps_authz_team_role::sql_types::TeamRole)]
        team_role: ::aps_authz_team_role::TeamRole,
    }
    impl TeamMember {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> TeamMemberKey {
            TeamMemberKey {
                team_namespace_id: self.team_namespace_id,
                team_id: self.team_id,
                user_id: self.user_id,
            }
        }
        /// Returns the key of the `memberships` row that foreign key
        /// `team_members (organization_namespace_id, organization_id, user_id)
        /// REFERENCES memberships (organization_namespace_id, organization_id,
        /// user_id)` references.
        #[inline]
        #[must_use]
        pub fn membership_key(&self) -> ::aps_organizations::MembershipKey {
            ::aps_organizations::MembershipKey {
                organization_namespace_id: self.organization_namespace_id,
                organization_id: self.organization_id,
                user_id: self.user_id,
            }
        }
    }
    /// The primary key of a row of `team_members`.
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
    pub struct TeamMemberKey {
        /// The `team_namespace_id` column of the key.
        pub team_namespace_id: ::rosetta_uuid::Uuid,
        /// The `team_id` column of the key.
        pub team_id: ::rosetta_uuid::Uuid,
        /// The `user_id` column of the key.
        pub user_id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `team_members` row from one key on its
    /// builder.
    pub trait SetTeamMemberKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: TeamMemberKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: TeamMemberKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetTeamMemberKey for T
    where
        T: ::diesel::associations::HasTable<Table = team_members::table>
            + ::diesel_builders::SetColumn<team_members::team_namespace_id>
            + ::diesel_builders::SetColumn<team_members::team_id>
            + ::diesel_builders::SetColumn<team_members::user_id>,
    {
        #[inline]
        fn key_ref(&mut self, key: TeamMemberKey) -> &mut Self {
            ::diesel_builders::SetColumn::<team_members::team_namespace_id>::set_column(
                self,
                key.team_namespace_id,
            );
            ::diesel_builders::SetColumn::<team_members::team_id>::set_column(self, key.team_id);
            ::diesel_builders::SetColumn::<team_members::user_id>::set_column(self, key.user_id);
            self
        }
    }
    impl ::diesel::expression_methods::EqAll<TeamMemberKey>
        for (team_members::team_namespace_id, team_members::team_id, team_members::user_id)
    {
        type Output = <(
            team_members::team_namespace_id,
            team_members::team_id,
            team_members::user_id,
        ) as ::diesel::expression_methods::EqAll<(
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
            ::rosetta_uuid::Uuid,
        )>>::Output;
        #[inline]
        fn eq_all(self, key: TeamMemberKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(
                self,
                (key.team_namespace_id, key.team_id, key.user_id),
            )
        }
    }
    /// Sets the `organization_namespace_id, organization_id, user_id` columns
    /// of a `team_members` row from one key on its builder.
    pub trait SetTeamMemberMembershipKey: Sized {
        /// Sets `organization_namespace_id`, `organization_id`, `user_id` from
        /// `key`.
        fn membership_key_ref(&mut self, key: ::aps_organizations::MembershipKey) -> &mut Self;
        /// Sets `organization_namespace_id`, `organization_id`, `user_id` from
        /// `key`.
        #[inline]
        #[must_use]
        fn membership_key(mut self, key: ::aps_organizations::MembershipKey) -> Self {
            self.membership_key_ref(key);
            self
        }
    }
    impl<T> SetTeamMemberMembershipKey for T
    where
        T: ::diesel_builders::SetColumn<team_members::organization_namespace_id>
            + ::diesel_builders::SetColumn<team_members::organization_id>
            + ::diesel_builders::SetColumn<team_members::user_id>,
    {
        #[inline]
        fn membership_key_ref(&mut self, key: ::aps_organizations::MembershipKey) -> &mut Self {
            ::diesel_builders::SetColumn::<team_members::organization_namespace_id>::set_column(
                self,
                key.organization_namespace_id,
            );
            ::diesel_builders::SetColumn::<team_members::organization_id>::set_column(
                self,
                key.organization_id,
            );
            ::diesel_builders::SetColumn::<team_members::user_id>::set_column(self, key.user_id);
            self
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(team_members, ::aps_organizations::memberships);
    ::diesel::allow_tables_to_appear_in_same_query!(team_members, ::aps_organizations::teams);
}
pub use team_members_model::*;
pub mod teams_model {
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
    /// Organization teams arranged in a parent hierarchy.
    #[table_model(ancestors(aps_organizations::grantees))]
    #[table_model(error = ::validation_errors::ValidationError)]
    #[table_model(record_error = ::validation_errors::ValidationError)]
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
            (organization_namespace_id, organization_id, parent_namespace_id, parent_id),
            (
                teams::organization_namespace_id,
                teams::organization_id,
                teams::namespace_id,
                teams::id
            )
        )
    )]
    #[table_model(default(
        aps_organizations::grantees::kind,
        ::aps_authz_grantee_kind::GranteeKind::Team
    ))]
    #[diesel(table_name = teams)]
    pub struct Team {
        /// Namespace containing the team grantee.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        namespace_id: ::rosetta_uuid::Uuid,
        /// Team identifier within its namespace.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        id: ::rosetta_uuid::Uuid,
        /// Constant `team` discriminator for the grantee reference.
        #[same_as(aps_organizations::grantees::kind)]
        #[table_model(database_default)]
        #[diesel(sql_type = ::aps_authz_grantee_kind::sql_types::GranteeKind)]
        kind: ::aps_authz_grantee_kind::GranteeKind,
        /// Namespace of the organization containing the team.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_namespace_id: ::rosetta_uuid::Uuid,
        /// Identifier of the organization containing the team.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        organization_id: ::rosetta_uuid::Uuid,
        /// Namespace of the parent team, absent for a root team.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_namespace_id: Option<::rosetta_uuid::Uuid>,
        /// Identifier of the parent team within the same organization.
        #[infallible]
        #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
        parent_id: Option<::rosetta_uuid::Uuid>,
    }
    ::diesel_builders::prelude::unique_index!(
        teams::organization_namespace_id,
        teams::organization_id,
        teams::namespace_id,
        teams::id
    );
    impl ::diesel_builders::ValidateColumn<teams::kind>
        for <teams::table as ::diesel_builders::TableExt>::NewValues
    {
        type Error = ::validation_errors::ValidationError;
        #[inline]
        fn validate_column(
            kind: &::aps_authz_grantee_kind::GranteeKind,
        ) -> Result<(), Self::Error> {
            use diesel::Column;
            if *kind != ::aps_authz_grantee_kind::GranteeKind::Team {
                return Err(::validation_errors::ValidationError::check_violated(
                    <crate::teams::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[crate::teams::kind::NAME],
                    "kind = 'team'::authz.grantee_kind",
                ));
            }
            Ok(())
        }
    }
    impl ::diesel_builders::ValidateRecord<teams::table>
        for <teams::table as ::diesel_builders::TableExt>::NewValues
    {
        #[inline]
        fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
            use diesel::Column;
            if let (Some(parent_namespace_id), Some(parent_id)) = (
                <Self as diesel_builders::MayGetColumn<
                    teams::parent_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    teams::parent_id,
                >>::may_get_column_ref(self),
            ) && (*parent_namespace_id).is_none() != (*parent_id).is_none()
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::teams::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::teams::parent_namespace_id::NAME,
                            crate::teams::parent_id::NAME,
                        ],
                        "(parent_namespace_id IS NULL) = (parent_id IS NULL)",
                    ),
                );
            }
            if let (
                Some(namespace_id),
                Some(id),
                Some(parent_namespace_id),
                Some(parent_id),
            ) = (
                <Self as diesel_builders::MayGetColumn<
                    teams::namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    teams::id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    teams::parent_namespace_id,
                >>::may_get_column_ref(self),
                <Self as diesel_builders::MayGetColumn<
                    teams::parent_id,
                >>::may_get_column_ref(self),
            )
                && (match (
                    (*parent_namespace_id)
                        .zip(Some(*namespace_id))
                        .map(|(left, right)| left != right),
                    (*parent_id).zip(Some(*id)).map(|(left, right)| left != right),
                ) {
                    (Some(true), _) | (_, Some(true)) => Some(true),
                    (Some(_), Some(_)) => Some(!true),
                    _ => None,
                }) == Some(false)
            {
                return Err(
                    ::validation_errors::ValidationError::check_violated(
                        <crate::teams::table as ::diesel_builders::TableExt>::TABLE_NAME,
                        &[
                            crate::teams::parent_namespace_id::NAME,
                            crate::teams::namespace_id::NAME,
                            crate::teams::parent_id::NAME,
                            crate::teams::id::NAME,
                        ],
                        "(parent_namespace_id <> namespace_id) OR (parent_id <> id)",
                    ),
                );
            }
            Ok(())
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::grantees::namespace_id> for Team {
        fn get_column_ref(
            &self,
        ) -> &<teams::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.namespace_id
        }
    }
    impl ::diesel_builders::GetColumn<aps_organizations::grantees::id> for Team {
        fn get_column_ref(&self) -> &<teams::id as ::diesel_builders::ColumnTyped>::ColumnType {
            &self.id
        }
    }
    impl Team {
        /// Returns the primary key of this row.
        #[inline]
        #[must_use]
        pub fn key(&self) -> TeamKey {
            TeamKey { namespace_id: self.namespace_id, id: self.id }
        }
        /// Returns the key of the `organizations` row that foreign key `teams
        /// (organization_namespace_id, organization_id) REFERENCES
        /// organizations (namespace_id, id)` references.
        #[inline]
        #[must_use]
        pub fn organization_key(&self) -> ::aps_organizations::OrganizationKey {
            ::aps_organizations::OrganizationKey {
                namespace_id: self.organization_namespace_id,
                id: self.organization_id,
            }
        }
    }
    /// The primary key of a row of `teams`.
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
    pub struct TeamKey {
        /// The `namespace_id` column of the key.
        pub namespace_id: ::rosetta_uuid::Uuid,
        /// The `id` column of the key.
        pub id: ::rosetta_uuid::Uuid,
    }
    /// Sets the primary key of a `teams` row from one key on its builder.
    pub trait SetTeamKey: Sized {
        /// Sets every column of the primary key from `key`.
        fn key_ref(&mut self, key: TeamKey) -> &mut Self;
        /// Sets every column of the primary key from `key`.
        #[inline]
        #[must_use]
        fn key(mut self, key: TeamKey) -> Self {
            self.key_ref(key);
            self
        }
    }
    impl<T> SetTeamKey for T
    where
        T: ::diesel::associations::HasTable<Table = teams::table>
            + ::diesel_builders::SetColumn<teams::namespace_id>
            + ::diesel_builders::SetColumn<teams::id>
            + ::diesel_builders::SetColumn<::aps_organizations::grantees::namespace_id>
            + ::diesel_builders::SetColumn<::aps_organizations::grantees::id>,
    {
        #[inline]
        fn key_ref(&mut self, key: TeamKey) -> &mut Self {
            ::diesel_builders::SetColumn::<teams::namespace_id>::set_column(self, key.namespace_id);
            ::diesel_builders::SetColumn::<teams::id>::set_column(self, key.id);
            ::diesel_builders::SetColumn::<::aps_organizations::grantees::namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<::aps_organizations::grantees::id>::set_column(
                self, key.id,
            );
            self
        }
    }
    impl From<TeamKey> for ::aps_organizations::GranteeKey {
        #[inline]
        fn from(key: TeamKey) -> Self {
            Self { namespace_id: key.namespace_id, id: key.id }
        }
    }
    impl ::diesel::expression_methods::EqAll<TeamKey> for (teams::namespace_id, teams::id) {
        type Output = <(teams::namespace_id, teams::id) as ::diesel::expression_methods::EqAll<
            (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
        >>::Output;
        #[inline]
        fn eq_all(self, key: TeamKey) -> Self::Output {
            ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
        }
    }
    /// Sets the `organization_namespace_id, organization_id` columns of a
    /// `teams` row from one key on its builder.
    pub trait SetTeamOrganizationKey: Sized {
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
    impl<T> SetTeamOrganizationKey for T
    where
        T: ::diesel_builders::SetColumn<teams::organization_namespace_id>
            + ::diesel_builders::SetColumn<teams::organization_id>,
    {
        #[inline]
        fn organization_key_ref(&mut self, key: ::aps_organizations::OrganizationKey) -> &mut Self {
            ::diesel_builders::SetColumn::<teams::organization_namespace_id>::set_column(
                self,
                key.namespace_id,
            );
            ::diesel_builders::SetColumn::<teams::organization_id>::set_column(self, key.id);
            self
        }
    }
    ::diesel::allow_tables_to_appear_in_same_query!(teams, ::aps_organizations::grantees);
    ::diesel::allow_tables_to_appear_in_same_query!(teams, ::aps_organizations::organizations);
}
pub use teams_model::*;
