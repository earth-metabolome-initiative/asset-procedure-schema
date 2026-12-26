//! The slots and steps a procedure template declares.

use aps_app_installations::*;
use aps_physical_asset_models::*;
use aps_resources::{
    asset_models_model::{GetAssetModelOrganizationId, GetAssetModelOrganizationNamespaceId},
    *,
};
use aps_value_declarations::*;
use diesel::{
    Connection, QueryDsl, RunQueryDsl,
    dsl::{Eq, Find, Update},
    query_dsl::methods::ExecuteDsl,
};
use diesel_builders::{BuildableTable, BuilderResult, GetModel, Insert, TableBuilder};
use rosetta_uuid::Uuid;
use validation_errors::ValidationError;

use crate::{
    SlotRole,
    validation::{IntoValidationError, flatten, validated},
};

/// The statement publishing a procedure template, which a generic caller of
/// [`ProcedureTemplateNode::publish`] bounds with `ExecuteDsl` on its
/// connection.
pub type Publish = Update<
    Find<procedure_templates::table, ProcedureTemplateKey>,
    Eq<procedure_templates::state_id, &'static str>,
>;

/// A procedure template, which declares the slots its assets fill and the
/// steps it runs as other templates.
pub trait ProcedureTemplateNode: GetModel<procedure_templates::table> {
    /// Inserts the slot `name` in `namespace`, the namespace the writer
    /// creates in. The slot binds from `minimum_count` to `maximum_count`
    /// assets of `asset_model` or a model below it, playing `role`. A
    /// `maximum_count` of `None` leaves the number unbounded.
    ///
    /// # Errors
    ///
    /// Returns the error of the connection, or of an empty or overlong name or
    /// a negative count.
    ///
    /// # Example
    ///
    /// ```rust
    /// use aps_app_installations::*;
    /// use aps_physical_asset_models::*;
    /// use aps_resources::*;
    /// use aps_test_utils::{Replica, Tenant};
    /// use aps_traits::{ProcedureTemplateNode, SlotRole};
    /// use aps_value_declarations::*;
    ///
    /// let mut replica = Replica::new();
    /// let tenant = replica.deliver(|conn| Ok(Tenant::insert(conn))).unwrap();
    /// replica.act_as(Some(tenant.user()));
    /// let slot = replica
    ///     .write(|conn| {
    ///         let dough = tenant.asset_model("Dough", None, conn);
    ///         let knead = tenant.procedure_template("Knead", conn);
    ///         let namespace = tenant.namespace();
    ///         Ok(knead.slot(namespace, "dough", &dough, SlotRole::Input, 1, Some(1), conn).unwrap())
    ///     })
    ///     .unwrap();
    /// assert_eq!(slot.role_id(), "input");
    /// ```
    #[expect(clippy::too_many_arguments, reason = "each argument is one column of the slot")]
    fn slot<C>(
        &self,
        namespace: Uuid,
        name: &str,
        asset_model: &impl GetModel<asset_models::table>,
        role: SlotRole,
        minimum_count: i32,
        maximum_count: Option<i32>,
        conn: &mut C,
    ) -> BuilderResult<ProcedureTemplateSlot, ValidationError>
    where
        TableBuilder<procedure_template_slots::table>:
            Insert<C, ValidationError: IntoValidationError>,
    {
        let template = self.get_model_ref();
        let template_key = template.key();
        let builder = validated(procedure_template_slots::table::try_builder())?
            .key(ProcedureTemplateSlotKey { namespace_id: namespace, id: Uuid::new_v4() })
            .organization_namespace_id(*template.organization_namespace_id())
            .organization_id(*template.organization_id())
            .procedure_template_namespace_id(template_key.namespace_id)
            .procedure_template_id(template_key.id);
        let model = asset_model.get_model_ref();
        let model_key = model.key();
        let builder = validated(builder.try_name(name))?
            .asset_model_namespace_id(model_key.namespace_id)
            .asset_model_id(model_key.id)
            .asset_model_organization_namespace_id(*model.organization_namespace_id())
            .asset_model_organization_id(*model.organization_id())
            .role_id(role.id());
        let builder =
            validated(builder.try_minimum_count(minimum_count))?.maximum_count(maximum_count);
        flatten(builder.insert(conn))
    }

    /// Inserts the step `name` in `namespace`, the namespace the writer
    /// creates in. The step sits at `position` among the steps of this
    /// template and runs the published template `child` as its only
    /// alternative.
    ///
    /// # Errors
    ///
    /// Returns the error of the connection, which refuses a `child` that is not
    /// published, or of an empty or overlong name or a negative position.
    ///
    /// # Example
    ///
    /// ```rust
    /// use aps_app_installations::*;
    /// use aps_physical_asset_models::*;
    /// use aps_resources::*;
    /// use aps_test_utils::{Replica, Tenant};
    /// use aps_traits::{ProcedureTemplateNode, SlotRole};
    /// use aps_value_declarations::*;
    ///
    /// let mut replica = Replica::new();
    /// let tenant = replica.deliver(|conn| Ok(Tenant::insert(conn))).unwrap();
    /// replica.act_as(Some(tenant.user()));
    /// let step = replica
    ///     .write(|conn| {
    ///         let namespace = tenant.namespace();
    ///         let pizza = tenant.procedure_template("Make a pizza", conn);
    ///         let knead = tenant.procedure_template("Knead", conn);
    ///         let dough = tenant.asset_model("Dough", None, conn);
    ///         knead.slot(namespace, "dough", &dough, SlotRole::Input, 1, Some(1), conn).unwrap();
    ///         knead.publish(conn)?;
    ///         Ok(pizza.step(namespace, &knead, "knead the dough", 0, conn).unwrap())
    ///     })
    ///     .unwrap();
    /// assert_eq!(*step.position(), 0);
    /// ```
    fn step<C>(
        &self,
        namespace: Uuid,
        child: &impl GetModel<procedure_templates::table>,
        name: &str,
        position: i32,
        conn: &mut C,
    ) -> BuilderResult<ProcedureTemplateStep, ValidationError>
    where
        TableBuilder<procedure_template_steps::table>:
            Insert<C, ValidationError: IntoValidationError>,
        TableBuilder<procedure_template_step_alternatives::table>:
            Insert<C, ValidationError: IntoValidationError>,
    {
        let template = self.get_model_ref();
        let template_key = template.key();
        let step_key = ProcedureTemplateStepKey { namespace_id: namespace, id: Uuid::new_v4() };
        let builder = procedure_template_steps::table::builder()
            .key(step_key)
            .organization_namespace_id(*template.organization_namespace_id())
            .organization_id(*template.organization_id())
            .parent_template_namespace_id(template_key.namespace_id)
            .parent_template_id(template_key.id);
        let builder = validated(builder.try_name(name))?;
        let step = flatten(validated(builder.try_position(position))?.insert(conn))?;
        let child_template = child.get_model_ref();
        let child_key = child_template.key();
        let alternative = procedure_template_step_alternatives::table::builder()
            .key(ProcedureTemplateStepAlternativeKey {
                step_namespace_id: step_key.namespace_id,
                step_id: step_key.id,
                parent_template_namespace_id: template_key.namespace_id,
                parent_template_id: template_key.id,
                child_template_namespace_id: child_key.namespace_id,
                child_template_id: child_key.id,
            })
            .organization_namespace_id(*template.organization_namespace_id())
            .organization_id(*template.organization_id())
            .child_template_organization_namespace_id(*child_template.organization_namespace_id())
            .child_template_organization_id(*child_template.organization_id());
        flatten(validated(alternative.try_position(0))?.insert(conn))?;
        Ok(step)
    }

    /// Publishes this draft template, freezing it so steps of other templates
    /// may run it and procedures may start from it.
    ///
    /// # Errors
    ///
    /// Returns the error of the connection, which refuses publishing a
    /// template whose slots and steps break the template rules.
    fn publish<C>(&self, conn: &mut C) -> diesel::QueryResult<usize>
    where
        C: Connection,
        Publish: ExecuteDsl<C>,
    {
        diesel::update(procedure_templates::table.find(self.get_model_ref().key()))
            .set(diesel::ExpressionMethods::eq(procedure_templates::state_id, "published"))
            .execute(conn)
    }
}

impl<T> ProcedureTemplateNode for T where T: GetModel<procedure_templates::table> {}
