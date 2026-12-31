//! The procedure templates a root template runs through its steps, each with
//! its slots, its parameters and the task graph of its steps.

use std::collections::BTreeMap;

use aps_procedure_template_parameters::{
    ProcedureTemplateParameter, procedure_template_parameters, procedure_template_step_parameters,
};
use aps_procedure_template_step_alternatives::{
    procedure_template_slot_bindings, procedure_template_step_alternatives,
};
use aps_procedure_template_steps::{procedure_template_step_edges, procedure_template_steps};
use aps_procedure_templates::{ProcedureTemplate, ProcedureTemplateKey, procedure_templates};
use aps_slot_roles::{ProcedureTemplateSlot, ProcedureTemplateSlotKey, procedure_template_slots};
use diesel_builders::{GetColumnExt, GetModel, LoadFirst, LoadMany};

use crate::{StepNode, TaskGraph, task_graph::alternative_child_template};

/// A procedure template with its slots, its parameters and the task graph of
/// its steps.
#[derive(Debug, Clone, PartialEq)]
pub struct TemplateNode {
    /// The template.
    template: ProcedureTemplate,
    /// The slots of the template, sorted by name and then by key.
    slots: Vec<ProcedureTemplateSlot>,
    /// The parameters of the template, sorted by name.
    parameters: Vec<ProcedureTemplateParameter>,
    /// The steps the template runs.
    task_graph: TaskGraph,
}

impl TemplateNode {
    /// The template.
    #[must_use]
    pub const fn template(&self) -> &ProcedureTemplate {
        &self.template
    }

    /// The slots of the template, sorted by name and then by key.
    #[must_use]
    pub fn slots(&self) -> &[ProcedureTemplateSlot] {
        &self.slots
    }

    /// The slot `key` of the template, if it declares one.
    #[must_use]
    pub fn slot(&self, key: ProcedureTemplateSlotKey) -> Option<&ProcedureTemplateSlot> {
        self.slots.iter().find(|slot| slot.key() == key)
    }

    /// The parameters of the template, sorted by name.
    #[must_use]
    pub fn parameters(&self) -> &[ProcedureTemplateParameter] {
        &self.parameters
    }

    /// The steps the template runs.
    #[must_use]
    pub const fn task_graph(&self) -> &TaskGraph {
        &self.task_graph
    }

    /// Whether the template runs no step.
    #[must_use]
    pub fn is_leaf(&self) -> bool {
        self.task_graph.is_empty()
    }
}

/// A root procedure template and every template its steps run, directly or
/// through the steps of those templates. A template run by several steps is
/// loaded once.
#[derive(Debug, Clone, PartialEq)]
pub struct ProcedureTemplateGraph {
    /// Key of the root template.
    root: ProcedureTemplateKey,
    /// The templates, by key.
    templates: BTreeMap<ProcedureTemplateKey, TemplateNode>,
}

impl ProcedureTemplateGraph {
    /// Loads the graph of `root` through `conn`.
    ///
    /// # Errors
    ///
    /// Returns the error of the connection.
    ///
    /// # Example
    ///
    /// ```rust
    /// use aps_test_utils::{Replica, Tenant};
    /// use procedure_template_visitor::ProcedureTemplateGraph;
    ///
    /// let mut replica = Replica::new();
    /// let tenant = replica.deliver(|conn| Ok(Tenant::insert(conn))).unwrap();
    /// replica.act_as(Some(tenant.user()));
    /// let graph = replica
    ///     .write(|conn| {
    ///         let pizza = tenant.pizza(&["Add toppings"], conn);
    ///         ProcedureTemplateGraph::new(pizza.template(), conn)
    ///     })
    ///     .unwrap();
    /// assert_eq!(graph.number_of_procedure_templates(), 4);
    /// assert!(graph.is_simple_path());
    /// ```
    pub fn new<C>(
        root: &impl GetModel<procedure_templates::table>,
        conn: &mut C,
    ) -> diesel::QueryResult<Self>
    where
        (procedure_templates::namespace_id, (procedure_templates::id,)): LoadFirst<C>,
        (
            procedure_template_slots::procedure_template_namespace_id,
            (procedure_template_slots::procedure_template_id,),
        ): LoadMany<C>,
        (
            procedure_template_steps::parent_template_namespace_id,
            (procedure_template_steps::parent_template_id,),
        ): LoadMany<C>,
        (
            procedure_template_step_alternatives::parent_template_namespace_id,
            (procedure_template_step_alternatives::parent_template_id,),
        ): LoadMany<C>,
        (
            procedure_template_step_edges::parent_template_namespace_id,
            (procedure_template_step_edges::parent_template_id,),
        ): LoadMany<C>,
        (
            procedure_template_slot_bindings::parent_template_namespace_id,
            (procedure_template_slot_bindings::parent_template_id,),
        ): LoadMany<C>,
        (
            procedure_template_parameters::procedure_template_namespace_id,
            (procedure_template_parameters::procedure_template_id,),
        ): LoadMany<C>,
        (
            procedure_template_step_parameters::parent_template_namespace_id,
            (procedure_template_step_parameters::parent_template_id,),
        ): LoadMany<C>,
    {
        let root = root.get_model_ref().key();
        let mut templates = BTreeMap::new();
        let mut pending = vec![root];
        while let Some(key) = pending.pop() {
            if templates.contains_key(&key) {
                continue;
            }
            let pair = (key.namespace_id, (key.id,));
            let template =
                <(procedure_templates::namespace_id, (procedure_templates::id,))>::load_first(
                    pair, conn,
                )?;
            let mut slots = <(
                procedure_template_slots::procedure_template_namespace_id,
                (procedure_template_slots::procedure_template_id,),
            )>::load_many(pair, conn)?;
            slots.sort_unstable_by(|left, right| {
                left.get_column_ref::<procedure_template_slots::name>()
                    .cmp(right.get_column_ref::<procedure_template_slots::name>())
                    .then_with(|| left.key().cmp(&right.key()))
            });
            let mut parameters = <(
                procedure_template_parameters::procedure_template_namespace_id,
                (procedure_template_parameters::procedure_template_id,),
            )>::load_many(pair, conn)?;
            parameters.sort_unstable_by(|left, right| {
                left.get_column_ref::<procedure_template_parameters::name>()
                    .cmp(right.get_column_ref::<procedure_template_parameters::name>())
            });
            let steps = <(
                procedure_template_steps::parent_template_namespace_id,
                (procedure_template_steps::parent_template_id,),
            )>::load_many(pair, conn)?;
            let alternatives = <(
                procedure_template_step_alternatives::parent_template_namespace_id,
                (procedure_template_step_alternatives::parent_template_id,),
            )>::load_many(pair, conn)?;
            pending.extend(alternatives.iter().map(alternative_child_template));
            let edges = <(
                procedure_template_step_edges::parent_template_namespace_id,
                (procedure_template_step_edges::parent_template_id,),
            )>::load_many(pair, conn)?;
            let bindings = <(
                procedure_template_slot_bindings::parent_template_namespace_id,
                (procedure_template_slot_bindings::parent_template_id,),
            )>::load_many(pair, conn)?;
            let fixed_parameters = <(
                procedure_template_step_parameters::parent_template_namespace_id,
                (procedure_template_step_parameters::parent_template_id,),
            )>::load_many(pair, conn)?;
            templates.insert(
                key,
                TemplateNode {
                    template,
                    slots,
                    parameters,
                    task_graph: TaskGraph::new(
                        steps,
                        alternatives,
                        edges,
                        bindings,
                        fixed_parameters,
                    ),
                },
            );
        }
        Ok(Self { root, templates })
    }

    /// The root template.
    #[must_use]
    pub fn root(&self) -> &TemplateNode {
        self.template(self.root)
    }

    /// The template `key`.
    ///
    /// # Panics
    ///
    /// Panics when `key` is not a template of the graph.
    #[must_use]
    pub fn template(&self, key: ProcedureTemplateKey) -> &TemplateNode {
        self.templates.get(&key).unwrap_or_else(|| panic!("template {key:?} is not in the graph"))
    }

    /// The template `step` runs, which is the child of its alternative at the
    /// lowest position.
    ///
    /// # Panics
    ///
    /// Panics when `step` offers no alternative.
    #[must_use]
    pub fn child_of(&self, step: &StepNode) -> &TemplateNode {
        self.template(step.child_template())
    }

    /// The template `step` belongs to.
    #[must_use]
    pub fn parent_of(&self, step: &StepNode) -> &TemplateNode {
        let step = step.step();
        self.template(ProcedureTemplateKey {
            namespace_id: *step
                .get_column_ref::<procedure_template_steps::parent_template_namespace_id>(),
            id: *step.get_column_ref::<procedure_template_steps::parent_template_id>(),
        })
    }

    /// The templates of the graph, sorted by key.
    pub fn templates(&self) -> impl Iterator<Item = &TemplateNode> {
        self.templates.values()
    }

    /// The number of distinct templates in the graph, the root included.
    #[must_use]
    pub fn number_of_procedure_templates(&self) -> usize {
        self.templates.len()
    }

    /// Whether the steps of every template form one chain.
    #[must_use]
    pub fn is_simple_path(&self) -> bool {
        self.templates.values().all(|node| node.task_graph.is_simple_path())
    }
}
