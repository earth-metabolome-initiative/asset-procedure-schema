//! The containment rules of container models.

use aps_organizations::*;
use aps_procedure_templates::*;
use aps_resources::{
    asset_models_model::{GetAssetModelOrganizationId, GetAssetModelOrganizationNamespaceId},
    *,
};
use diesel_builders::{BuildableTable, BuilderResult, GetModel, Insert, TableBuilder};
use rosetta_uuid::Uuid;
use validation_errors::ValidationError;

use crate::validation::{IntoValidationError, flatten, validated};

/// A container model that admits other physical asset models.
pub trait CanContain: GetModel<container_models::table> + GetModel<asset_models::table> {
    /// Inserts, in `namespace`, the namespace the writer creates in, the rule
    /// letting this container model hold up to `quantity` assets of
    /// `contained`, in the container model's project, created by
    /// `created_by`.
    ///
    /// # Errors
    ///
    /// Returns the error of the connection, or of a quantity that is not
    /// positive.
    ///
    /// # Example
    ///
    /// ```rust
    /// use aps_procedure_templates::*;
    /// use aps_resources::*;
    /// use aps_test_utils::{Replica, Tenant};
    /// use aps_traits::CanContain;
    ///
    /// let mut replica = Replica::new();
    /// let tenant = replica.deliver(|conn| Ok(Tenant::insert(conn))).unwrap();
    /// replica.act_as(Some(tenant.user()));
    /// let rule = replica
    ///     .write(|conn| {
    ///         let flask = tenant.container_model("Flask", conn);
    ///         let vial = tenant.physical_asset_model("Vial", conn);
    ///         let namespace = tenant.namespace();
    ///         Ok(flask.can_contain(namespace, &vial, 10, tenant.user(), conn).unwrap())
    ///     })
    ///     .unwrap();
    /// assert_eq!(*rule.quantity(), 10);
    /// ```
    fn can_contain<C>(
        &self,
        namespace: Uuid,
        contained: &impl GetModel<physical_asset_models::table>,
        quantity: i16,
        created_by: Uuid,
        conn: &mut C,
    ) -> BuilderResult<ContainerCompatibilityRule, ValidationError>
    where
        TableBuilder<container_compatibility_rules::table>:
            Insert<C, ValidationError: IntoValidationError>,
    {
        let container: &AssetModel = GetModel::<asset_models::table>::get_model_ref(self);
        let organization = OrganizationKey {
            namespace_id: *container.organization_namespace_id(),
            id: *container.organization_id(),
        };
        let (project_namespace, project) =
            (*container.project_namespace_id(), *container.project_id());
        let builder = SetContainerCompatibilityRuleKey::key(
            validated(container_compatibility_rules::table::try_builder())?,
            ContainerCompatibilityRuleKey { namespace_id: namespace, id: Uuid::new_v4() },
        );
        let builder = SetResourceOrganizationKey::organization_key(builder, organization);
        let builder = SetResourceParentNamespaceId::parent_namespace_id(builder, project_namespace);
        let builder = SetResourceParentId::parent_id(builder, project);
        let builder =
            SetContainerCompatibilityRuleOrganizationNamespaceId::organization_namespace_id(
                builder,
                organization.namespace_id,
            );
        let builder =
            SetContainerCompatibilityRuleOrganizationId::organization_id(builder, organization.id)
                .project_namespace_id(project_namespace)
                .project_id(project)
                .created_by_id(created_by);
        let container_key = GetModel::<container_models::table>::get_model_ref(self).key();
        let builder = validated(
            builder
                .try_table_name_id(aps_public_table_kind::TableKind::ContainerCompatibilityRules),
        )?
        .container_model_namespace_id(container_key.namespace_id)
        .container_model_id(container_key.id);
        let contained = contained.get_model_ref();
        let contained_key = contained.key();
        let builder = builder
            .contained_asset_model_namespace_id(contained_key.namespace_id)
            .contained_asset_model_id(contained_key.id)
            .contained_asset_model_organization_namespace_id(*contained.organization_namespace_id())
            .contained_asset_model_organization_id(*contained.organization_id());
        flatten(validated(builder.try_quantity(quantity))?.insert(conn))
    }
}

impl<T> CanContain for T where T: GetModel<container_models::table> + GetModel<asset_models::table> {}
