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
/// The closing decision of a submission, absent while the submission is open.
#[table_model(ancestors(aps_resources::resources))]
#[table_model(error = ::validation_errors::ValidationError)]
#[table_model(record_error = ::validation_errors::ValidationError)]
#[diesel(primary_key(namespace_id, id))]
#[table_model(default(
    aps_resources::resources::kind,
    ::aps_authz_resource_kind::ResourceKind::Submission
))]
#[diesel(table_name = submission_decisions)]
pub struct SubmissionDecision {
    /// Namespace of the decided submission.
    #[infallible]
    #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
    namespace_id: ::rosetta_uuid::Uuid,
    /// Identifier of the decided submission.
    #[infallible]
    #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
    id: ::rosetta_uuid::Uuid,
    /// Resource category of the decided submission, always `submission`.
    #[table_model(generated)]
    #[diesel(sql_type = ::aps_authz_resource_kind::sql_types::ResourceKind)]
    kind: ::aps_authz_resource_kind::ResourceKind,
    /// How the submission was closed, one of `accepted`, `dismissed` or
    /// `withdrawn`.
    #[infallible]
    #[diesel(sql_type = ::aps_authz_submission_outcome::sql_types::SubmissionOutcome)]
    outcome: ::aps_authz_submission_outcome::SubmissionOutcome,
    /// Identity of the user who decided, absent when an installation decided
    /// alone.
    #[table_model(database_default)]
    #[infallible]
    #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
    decided_by_id: Option<::rosetta_uuid::Uuid>,
    /// Namespace of the installation that decided, alone or acting for the
    /// user.
    #[table_model(database_default)]
    #[infallible]
    #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
    decided_by_installation_namespace_id: Option<::rosetta_uuid::Uuid>,
    /// Identifier of the installation that decided, alone or acting for the
    /// user.
    #[table_model(database_default)]
    #[infallible]
    #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
    decided_by_installation_id: Option<::rosetta_uuid::Uuid>,
    /// Time of the decision.
    #[table_model(database_default)]
    #[infallible]
    #[diesel(sql_type = ::rosetta_utc::diesel_impls::TimestampUTC)]
    decided_at: ::rosetta_utc::TimestampUTC,
    /// Namespace of the proposal the decision was taken on, which closing
    /// deletes.
    #[infallible]
    #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
    proposal_namespace_id: ::rosetta_uuid::Uuid,
    /// Identifier of the proposal the decision was taken on, which closing
    /// deletes.
    #[infallible]
    #[diesel(sql_type = ::rosetta_uuid::diesel_impls::Uuid)]
    proposal_id: ::rosetta_uuid::Uuid,
}
impl ::diesel_builders::ValidateRecord<submission_decisions::table>
    for <submission_decisions::table as ::diesel_builders::TableExt>::NewValues
{
    #[inline]
    fn validate_record(&self) -> Result<(), ::validation_errors::ValidationError> {
        use diesel::Column;
        if let (Some(decided_by_installation_namespace_id), Some(decided_by_installation_id)) = (
            <Self as diesel_builders::MayGetColumn<
                submission_decisions::decided_by_installation_namespace_id,
            >>::may_get_column_ref(self)
            .or(Some(&None)),
            <Self as diesel_builders::MayGetColumn<
                submission_decisions::decided_by_installation_id,
            >>::may_get_column_ref(self)
            .or(Some(&None)),
        ) && (*decided_by_installation_namespace_id).is_none()
            != (*decided_by_installation_id).is_none()
        {
            return Err(::validation_errors::ValidationError::check_violated(
                <crate::submission_decisions::table as ::diesel_builders::TableExt>::TABLE_NAME,
                &[
                    crate::submission_decisions::decided_by_installation_namespace_id::NAME,
                    crate::submission_decisions::decided_by_installation_id::NAME,
                ],
                "(decided_by_installation_namespace_id IS NULL) = (decided_by_installation_id IS NULL)",
            ));
        }
        if let (Some(decided_by_id), Some(decided_by_installation_id)) = (
            <Self as diesel_builders::MayGetColumn<
                submission_decisions::decided_by_id,
            >>::may_get_column_ref(self)
                .or(Some(&None)),
            <Self as diesel_builders::MayGetColumn<
                submission_decisions::decided_by_installation_id,
            >>::may_get_column_ref(self)
                .or(Some(&None)),
        ) && !((*decided_by_id).is_some() || (*decided_by_installation_id).is_some())
        {
            return Err(
                ::validation_errors::ValidationError::check_violated(
                    <crate::submission_decisions::table as ::diesel_builders::TableExt>::TABLE_NAME,
                    &[
                        crate::submission_decisions::decided_by_id::NAME,
                        crate::submission_decisions::decided_by_installation_id::NAME,
                    ],
                    "(decided_by_id IS NOT NULL) OR (decided_by_installation_id IS NOT NULL)",
                ),
            );
        }
        Ok(())
    }
}
impl ::diesel_builders::GetColumn<aps_resources::resources::namespace_id> for SubmissionDecision {
    fn get_column_ref(
        &self,
    ) -> &<submission_decisions::namespace_id as ::diesel_builders::ColumnTyped>::ColumnType {
        &self.namespace_id
    }
}
impl ::diesel_builders::GetColumn<aps_resources::resources::id> for SubmissionDecision {
    fn get_column_ref(
        &self,
    ) -> &<submission_decisions::id as ::diesel_builders::ColumnTyped>::ColumnType {
        &self.id
    }
}
impl SubmissionDecision {
    /// Returns the primary key of this row.
    #[inline]
    #[must_use]
    pub fn key(&self) -> SubmissionDecisionKey {
        SubmissionDecisionKey { namespace_id: self.namespace_id, id: self.id }
    }
}
/// The primary key of a row of `submission_decisions`.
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
pub struct SubmissionDecisionKey {
    /// The `namespace_id` column of the key.
    pub namespace_id: ::rosetta_uuid::Uuid,
    /// The `id` column of the key.
    pub id: ::rosetta_uuid::Uuid,
}
/// Sets the primary key of a `submission_decisions` row from one key on its
/// builder.
pub trait SetSubmissionDecisionKey: Sized {
    /// Sets every column of the primary key from `key`.
    fn key_ref(&mut self, key: SubmissionDecisionKey) -> &mut Self;
    /// Sets every column of the primary key from `key`.
    #[inline]
    #[must_use]
    fn key(mut self, key: SubmissionDecisionKey) -> Self {
        self.key_ref(key);
        self
    }
}
impl<T> SetSubmissionDecisionKey for T
where
    T: ::diesel::associations::HasTable<Table = submission_decisions::table>
        + ::diesel_builders::SetColumn<submission_decisions::namespace_id>
        + ::diesel_builders::SetColumn<submission_decisions::id>
        + ::diesel_builders::SetColumn<::aps_resources::resources::namespace_id>
        + ::diesel_builders::SetColumn<::aps_resources::resources::id>,
{
    #[inline]
    fn key_ref(&mut self, key: SubmissionDecisionKey) -> &mut Self {
        ::diesel_builders::SetColumn::<submission_decisions::namespace_id>::set_column(
            self,
            key.namespace_id,
        );
        ::diesel_builders::SetColumn::<submission_decisions::id>::set_column(self, key.id);
        ::diesel_builders::SetColumn::<::aps_resources::resources::namespace_id>::set_column(
            self,
            key.namespace_id,
        );
        ::diesel_builders::SetColumn::<::aps_resources::resources::id>::set_column(self, key.id);
        self
    }
}
impl From<SubmissionDecisionKey> for ::aps_resources::ResourceKey {
    #[inline]
    fn from(key: SubmissionDecisionKey) -> Self {
        Self { namespace_id: key.namespace_id, id: key.id }
    }
}
impl ::diesel::expression_methods::EqAll<SubmissionDecisionKey>
    for (submission_decisions::namespace_id, submission_decisions::id)
{
    type Output = <(
        submission_decisions::namespace_id,
        submission_decisions::id,
    ) as ::diesel::expression_methods::EqAll<
        (::rosetta_uuid::Uuid, ::rosetta_uuid::Uuid),
    >>::Output;
    #[inline]
    fn eq_all(self, key: SubmissionDecisionKey) -> Self::Output {
        ::diesel::expression_methods::EqAll::eq_all(self, (key.namespace_id, key.id))
    }
}
::diesel::allow_tables_to_appear_in_same_query!(submission_decisions, ::aps_resources::resources);
