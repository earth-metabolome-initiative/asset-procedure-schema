//! Rows tests start from, written through the builders of the regenerated
//! `aps/` crates on any Diesel connection.

use std::fmt::Debug;

use aps_authz_membership_state::MembershipState;
use aps_authz_resource_kind::ResourceKind;
use aps_authz_role::Role;
use aps_organizations::*;
use aps_procedure_templates::*;
use aps_resources::{
    asset_models_model::{SetAssetModelOrganizationId, SetAssetModelOrganizationNamespaceId},
    *,
};
use aps_value_declarations::*;
use diesel::{
    Connection, Insertable, RunQueryDsl, query_builder::InsertStatement,
    query_dsl::methods::ExecuteDsl,
};
use diesel_builders::{BuildableTable, Insert, LoadFirst, NestedModel, TableBuilder};
use rosetta_uuid::Uuid;

/// A user who administers an organization holding one project, the rows the
/// server delivers to that user's replica.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Tenant {
    /// The administering user.
    user: Uuid,
    /// The namespace the user creates in.
    namespace: Uuid,
    /// The organization the user administers.
    organization: OrganizationKey,
    /// The project of the organization.
    project: ResourceKey,
}

/// A `resources` row as the server delivers it, carrying the parent's kind
/// the server's insert trigger filled, which the builder leaves to the
/// database.
#[derive(Debug, Insertable)]
#[diesel(table_name = resources)]
pub struct DeliveredResource {
    /// Namespace of the resource.
    namespace_id: Uuid,
    /// The resource.
    id: Uuid,
    /// The kind of the resource.
    kind: ResourceKind,
    /// Namespace of the organization owning the resource.
    organization_namespace_id: Uuid,
    /// The organization owning the resource.
    organization_id: Uuid,
    /// Namespace of the parent resource.
    parent_namespace_id: Option<Uuid>,
    /// The parent resource.
    parent_id: Option<Uuid>,
    /// The kind of the parent resource.
    parent_kind: Option<ResourceKind>,
}

impl Tenant {
    /// Inserts a new user owning a new namespace, an organization the user
    /// is an active admin member of with the admin grant its founding gives,
    /// and a project in it, all in the user's namespace.
    ///
    /// # Panics
    ///
    /// Panics when the connection refuses a row.
    pub fn insert<C>(conn: &mut C) -> Self
    where
        TableBuilder<users::table>: Insert<C, ValidationError: Debug>,
        TableBuilder<organizations::table>: Insert<C, ValidationError: Debug>,
        TableBuilder<resources::table>: Insert<C, ValidationError: Debug>,
        TableBuilder<memberships::table>: Insert<C, ValidationError: Debug>,
        TableBuilder<user_grants::table>: Insert<C, ValidationError: Debug>,
        (user_grants::resource_namespace_id, (user_grants::resource_id, (user_grants::user_id,))):
            LoadFirst<C>,
        C: Connection,
        InsertStatement<
            resources::table,
            <DeliveredResource as Insertable<resources::table>>::Values,
        >: ExecuteDsl<C>,
    {
        let namespace = Uuid::new_v4();
        let tenant = Self {
            user: Uuid::new_v4(),
            namespace,
            organization: OrganizationKey { namespace_id: namespace, id: Uuid::new_v4() },
            project: ResourceKey { namespace_id: namespace, id: Uuid::new_v4() },
        };
        users::table::try_builder()
            .expect("user defaults")
            .id(tenant.user)
            .owned_namespace_id(namespace)
            .insert(conn)
            .expect("user");
        SetOrganizationKey::key(
            organizations::table::try_builder().expect("organization defaults"),
            tenant.organization,
        )
        .created_by_id(tenant.user)
        .insert(conn)
        .expect("organization");
        resources::table::builder()
            .key(ResourceKey { namespace_id: namespace, id: tenant.organization.id })
            .kind(ResourceKind::Organization)
            .organization_key(tenant.organization)
            .insert(conn)
            .expect("organization resource");
        memberships::table::builder()
            .organization_key(tenant.organization)
            .user_id(tenant.user)
            .state(MembershipState::Active)
            .insert(conn)
            .expect("membership");
        // `memberships_founder_admin` writes it on PostgreSQL.
        match <(
            user_grants::resource_namespace_id,
            (user_grants::resource_id, (user_grants::user_id,)),
        )>::load_first((namespace, (tenant.organization.id, (tenant.user,))), conn)
        {
            Ok(_) => {}
            Err(diesel::result::Error::NotFound) => {
                user_grants::table::builder()
                    .key(UserGrantKey {
                        resource_namespace_id: namespace,
                        resource_id: tenant.organization.id,
                        user_id: tenant.user,
                    })
                    .organization_namespace_id(namespace)
                    .organization_id(tenant.organization.id)
                    .resource_kind(ResourceKind::Organization)
                    .role(Role::Admin)
                    .insert(conn)
                    .expect("founder admin grant");
            }
            Err(error) => panic!("founder admin grant lookup: {error}"),
        }
        diesel::insert_into(resources::table)
            .values(DeliveredResource {
                namespace_id: tenant.project.namespace_id,
                id: tenant.project.id,
                kind: ResourceKind::Project,
                organization_namespace_id: namespace,
                organization_id: tenant.organization.id,
                parent_namespace_id: Some(namespace),
                parent_id: Some(tenant.organization.id),
                parent_kind: Some(ResourceKind::Organization),
            })
            .execute(conn)
            .expect("project resource");
        tenant
    }

    /// The administering user.
    #[must_use]
    pub const fn user(&self) -> Uuid {
        self.user
    }

    /// The namespace the user creates in.
    #[must_use]
    pub const fn namespace(&self) -> Uuid {
        self.namespace
    }

    /// The organization the user administers.
    #[must_use]
    pub const fn organization(&self) -> OrganizationKey {
        self.organization
    }

    /// The project of the organization.
    #[must_use]
    pub const fn project(&self) -> ResourceKey {
        self.project
    }

    /// Inserts an asset model named `name` in the project, below `parent`.
    ///
    /// # Panics
    ///
    /// Panics when the connection refuses a row.
    pub fn asset_model<C>(
        &self,
        name: &str,
        parent: Option<AssetModelKey>,
        conn: &mut C,
    ) -> NestedModel<asset_models::table>
    where
        TableBuilder<asset_models::table>: Insert<C, ValidationError: Debug>,
    {
        let key = AssetModelKey { namespace_id: self.namespace, id: Uuid::new_v4() };
        let builder = SetAssetModelKey::key(
            asset_models::table::try_builder().expect("asset model defaults"),
            key,
        );
        let builder = SetResourceOrganizationKey::organization_key(builder, self.organization);
        let builder =
            SetResourceParentNamespaceId::parent_namespace_id(builder, self.project.namespace_id);
        let builder = SetResourceParentId::parent_id(builder, self.project.id);
        let builder = SetAssetModelOrganizationNamespaceId::organization_namespace_id(
            builder,
            self.organization.namespace_id,
        );
        let mut builder =
            SetAssetModelOrganizationId::organization_id(builder, self.organization.id)
                .project_namespace_id(self.project.namespace_id)
                .project_id(self.project.id)
                .created_by_id(self.user)
                .table_name_id(aps_public_table_kind::TableKind::AssetModels)
                .try_name(name)
                .expect("asset model name");
        if let Some(parent) = parent {
            builder = builder
                .parent_model_namespace_id(Some(parent.namespace_id))
                .parent_model_id(Some(parent.id))
                .parent_model_organization_namespace_id(Some(self.organization.namespace_id))
                .parent_model_organization_id(Some(self.organization.id));
        }
        builder.insert_nested(conn).expect("asset model")
    }

    /// Inserts a physical asset model named `name` in the project.
    ///
    /// # Panics
    ///
    /// Panics when the connection refuses a row.
    pub fn physical_asset_model<C>(
        &self,
        name: &str,
        conn: &mut C,
    ) -> NestedModel<physical_asset_models::table>
    where
        TableBuilder<physical_asset_models::table>: Insert<C, ValidationError: Debug>,
    {
        let key = PhysicalAssetModelKey { namespace_id: self.namespace, id: Uuid::new_v4() };
        let builder = SetPhysicalAssetModelKey::key(
            physical_asset_models::table::try_builder().expect("physical asset model defaults"),
            key,
        );
        let builder = SetResourceOrganizationKey::organization_key(builder, self.organization);
        let builder =
            SetResourceParentNamespaceId::parent_namespace_id(builder, self.project.namespace_id);
        let builder = SetResourceParentId::parent_id(builder, self.project.id);
        let builder = SetAssetModelProjectNamespaceId::project_namespace_id(
            builder,
            self.project.namespace_id,
        );
        let builder = SetAssetModelProjectId::project_id(builder, self.project.id)
            .created_by_id(self.user)
            .try_name(name)
            .expect("physical asset model name");
        let builder = SetAssetModelTableNameId::table_name_id(
            builder,
            aps_public_table_kind::TableKind::PhysicalAssetModels,
        );
        let builder = SetAssetModelOrganizationNamespaceId::organization_namespace_id(
            builder,
            self.organization.namespace_id,
        );
        let builder = SetAssetModelOrganizationId::organization_id(builder, self.organization.id);
        let builder = SetPhysicalAssetModelOrganizationNamespaceId::organization_namespace_id(
            builder,
            self.organization.namespace_id,
        );
        SetPhysicalAssetModelOrganizationId::organization_id(builder, self.organization.id)
            .insert_nested(conn)
            .expect("physical asset model")
    }

    /// Inserts a container model named `name` in the project.
    ///
    /// # Panics
    ///
    /// Panics when the connection refuses a row.
    pub fn container_model<C>(
        &self,
        name: &str,
        conn: &mut C,
    ) -> NestedModel<container_models::table>
    where
        TableBuilder<container_models::table>: Insert<C, ValidationError: Debug>,
    {
        let key = ContainerModelKey { namespace_id: self.namespace, id: Uuid::new_v4() };
        let builder = SetContainerModelKey::key(
            container_models::table::try_builder().expect("container model defaults"),
            key,
        );
        let builder = SetResourceOrganizationKey::organization_key(builder, self.organization);
        let builder =
            SetResourceParentNamespaceId::parent_namespace_id(builder, self.project.namespace_id);
        let builder = SetResourceParentId::parent_id(builder, self.project.id);
        let builder = SetAssetModelProjectNamespaceId::project_namespace_id(
            builder,
            self.project.namespace_id,
        );
        let builder = SetAssetModelProjectId::project_id(builder, self.project.id)
            .created_by_id(self.user)
            .try_name(name)
            .expect("container model name");
        let builder = SetAssetModelTableNameId::table_name_id(
            builder,
            aps_public_table_kind::TableKind::ContainerModels,
        );
        let builder = SetAssetModelOrganizationNamespaceId::organization_namespace_id(
            builder,
            self.organization.namespace_id,
        );
        let builder = SetAssetModelOrganizationId::organization_id(builder, self.organization.id);
        let builder = SetPhysicalAssetModelOrganizationNamespaceId::organization_namespace_id(
            builder,
            self.organization.namespace_id,
        );
        let builder =
            SetPhysicalAssetModelOrganizationId::organization_id(builder, self.organization.id);
        let builder = SetContainerModelOrganizationNamespaceId::organization_namespace_id(
            builder,
            self.organization.namespace_id,
        );
        SetContainerModelOrganizationId::organization_id(builder, self.organization.id)
            .insert_nested(conn)
            .expect("container model")
    }

    /// Inserts a draft procedure template named `name` in the project.
    ///
    /// # Panics
    ///
    /// Panics when the connection refuses a row.
    pub fn procedure_template<C>(
        &self,
        name: &str,
        conn: &mut C,
    ) -> NestedModel<procedure_templates::table>
    where
        TableBuilder<procedure_templates::table>: Insert<C, ValidationError: Debug>,
    {
        let id = Uuid::new_v4();
        let builder = SetProcedureTemplateKey::key(
            procedure_templates::table::try_builder().expect("procedure template defaults"),
            ProcedureTemplateKey { namespace_id: self.namespace, id },
        );
        let builder = SetResourceOrganizationKey::organization_key(builder, self.organization);
        let builder =
            SetResourceParentNamespaceId::parent_namespace_id(builder, self.project.namespace_id);
        let builder = SetResourceParentId::parent_id(builder, self.project.id);
        let builder = SetProcedureTemplateOrganizationNamespaceId::organization_namespace_id(
            builder,
            self.organization.namespace_id,
        );
        SetProcedureTemplateOrganizationId::organization_id(builder, self.organization.id)
            .project_namespace_id(self.project.namespace_id)
            .project_id(self.project.id)
            .first_version_namespace_id(self.namespace)
            .first_version_id(id)
            .live_namespace_id(self.namespace)
            .live_id(id)
            .kind(ResourceKind::Ownable)
            .created_by_id(self.user)
            .table_name_id(aps_public_table_kind::TableKind::ProcedureTemplates)
            .try_name(name)
            .expect("procedure template name")
            .insert_nested(conn)
            .expect("procedure template")
    }
}
