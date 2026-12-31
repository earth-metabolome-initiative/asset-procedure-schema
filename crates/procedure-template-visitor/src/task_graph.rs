//! The steps of a procedure template and the edges ordering them.

use std::collections::BTreeMap;

use aps_procedure_template_parameters::{
    ProcedureTemplateParameterKey, ProcedureTemplateStepParameter,
    procedure_template_step_parameters,
};
use aps_procedure_template_step_alternatives::{
    ProcedureTemplateSlotBinding, ProcedureTemplateStepAlternative,
    procedure_template_slot_bindings, procedure_template_step_alternatives,
};
use aps_procedure_template_steps::{
    ProcedureTemplateStep, ProcedureTemplateStepEdge, ProcedureTemplateStepKey,
    procedure_template_step_edges, procedure_template_steps,
};
use aps_procedure_templates::ProcedureTemplateKey;
use aps_slot_roles::ProcedureTemplateSlotKey;
use diesel_builders::GetColumnExt;

/// The slot of the template a step runs that `binding` fills.
pub(crate) fn child_slot(binding: &ProcedureTemplateSlotBinding) -> ProcedureTemplateSlotKey {
    ProcedureTemplateSlotKey {
        procedure_template_namespace_id:
            binding.get_column::<procedure_template_slot_bindings::child_template_namespace_id>(),
        procedure_template_id: binding
            .get_column::<procedure_template_slot_bindings::child_template_id>(),
        namespace_id: binding
            .get_column::<procedure_template_slot_bindings::child_slot_namespace_id>(),
        id: binding.get_column::<procedure_template_slot_bindings::child_slot_id>(),
    }
}

/// The template `alternative` runs.
pub(crate) fn alternative_child_template(
    alternative: &ProcedureTemplateStepAlternative,
) -> ProcedureTemplateKey {
    ProcedureTemplateKey {
        namespace_id: alternative
            .get_column::<procedure_template_step_alternatives::child_template_namespace_id>(),
        id: alternative.get_column::<procedure_template_step_alternatives::child_template_id>(),
    }
}

/// The slot of the step's parent template whose assets `binding` hands down.
pub(crate) fn parent_slot(binding: &ProcedureTemplateSlotBinding) -> ProcedureTemplateSlotKey {
    ProcedureTemplateSlotKey {
        procedure_template_namespace_id:
            binding.get_column::<procedure_template_slot_bindings::parent_template_namespace_id>(),
        procedure_template_id: binding
            .get_column::<procedure_template_slot_bindings::parent_template_id>(),
        namespace_id: binding
            .get_column::<procedure_template_slot_bindings::parent_slot_namespace_id>(),
        id: binding.get_column::<procedure_template_slot_bindings::parent_slot_id>(),
    }
}

/// A step of a procedure template, with the slot bindings handing its child
/// template's slots the parent's assets and the values it fixes for its child
/// template's parameters.
#[derive(Debug, Clone, PartialEq)]
pub struct StepNode {
    /// The step.
    step: ProcedureTemplateStep,
    /// The alternatives of the step, sorted by position.
    alternatives: Vec<ProcedureTemplateStepAlternative>,
    /// The bindings of the step, sorted by child slot.
    bindings: Vec<ProcedureTemplateSlotBinding>,
    /// The values the step fixes for parameters of its child template, sorted
    /// by parameter.
    parameters: Vec<ProcedureTemplateStepParameter>,
    /// Indices of the steps that complete before this one starts.
    predecessors: Vec<usize>,
    /// Indices of the steps that start after this one completes.
    successors: Vec<usize>,
}

impl StepNode {
    /// The step.
    #[must_use]
    pub const fn step(&self) -> &ProcedureTemplateStep {
        &self.step
    }

    /// The alternatives of the step, sorted by position.
    #[must_use]
    pub fn alternatives(&self) -> &[ProcedureTemplateStepAlternative] {
        &self.alternatives
    }

    /// The template the step runs, which is the child of its alternative at
    /// the lowest position.
    ///
    /// # Panics
    ///
    /// Panics when the step offers no alternative.
    #[must_use]
    pub fn child_template(&self) -> ProcedureTemplateKey {
        alternative_child_template(
            self.alternatives
                .first()
                .unwrap_or_else(|| panic!("step {:?} offers no alternative", self.step.key())),
        )
    }

    /// The bindings of the step, sorted by child slot.
    #[must_use]
    pub fn bindings(&self) -> &[ProcedureTemplateSlotBinding] {
        &self.bindings
    }

    /// The slot of the parent template whose assets the step runs once per
    /// asset, if the step repeats.
    #[must_use]
    pub fn repeat_slot(&self) -> Option<ProcedureTemplateSlotKey> {
        let (Some(namespace_id), Some(id)) = (
            self.step.get_column::<procedure_template_steps::flow_slot_namespace_id>(),
            self.step.get_column::<procedure_template_steps::flow_slot_id>(),
        ) else {
            return None;
        };
        Some(ProcedureTemplateSlotKey {
            procedure_template_namespace_id: self
                .step
                .get_column::<procedure_template_steps::parent_template_namespace_id>(
            ),
            procedure_template_id: self
                .step
                .get_column::<procedure_template_steps::parent_template_id>(),
            namespace_id,
            id,
        })
    }

    /// The binding filling `slot`, a slot of the template the step runs, if
    /// the step binds it.
    #[must_use]
    pub fn binding_of(
        &self,
        slot: ProcedureTemplateSlotKey,
    ) -> Option<&ProcedureTemplateSlotBinding> {
        self.bindings
            .binary_search_by(|binding| child_slot(binding).cmp(&slot))
            .ok()
            .map(|index| &self.bindings[index])
    }

    /// The values the step fixes for parameters of its child template, sorted
    /// by parameter.
    #[must_use]
    pub fn parameters(&self) -> &[ProcedureTemplateStepParameter] {
        &self.parameters
    }
}

/// The steps of a procedure template in `position` order, which is
/// topological for its step edges. A template running no step has an empty
/// task graph.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TaskGraph {
    /// The steps, sorted by position and then by key.
    steps: Vec<StepNode>,
}

impl TaskGraph {
    /// Builds the task graph of `steps`, each running its `alternatives`,
    /// ordered by `edges`, binding slots through `bindings` and fixing child
    /// parameters through `parameters`, all of one parent template.
    ///
    /// # Panics
    ///
    /// Panics when an alternative, an edge, a binding or a fixed parameter
    /// names a step outside `steps`, which the composite keys of the schema
    /// rule out.
    pub(crate) fn new(
        mut steps: Vec<ProcedureTemplateStep>,
        alternatives: Vec<ProcedureTemplateStepAlternative>,
        edges: Vec<ProcedureTemplateStepEdge>,
        bindings: Vec<ProcedureTemplateSlotBinding>,
        parameters: Vec<ProcedureTemplateStepParameter>,
    ) -> Self {
        steps.sort_unstable_by_key(|step| {
            (step.get_column::<procedure_template_steps::position>(), step.key())
        });
        let index: BTreeMap<ProcedureTemplateStepKey, usize> =
            steps.iter().enumerate().map(|(position, step)| (step.key(), position)).collect();
        let mut steps: Vec<StepNode> = steps
            .into_iter()
            .map(|step| {
                StepNode {
                    step,
                    alternatives: Vec::new(),
                    bindings: Vec::new(),
                    parameters: Vec::new(),
                    predecessors: Vec::new(),
                    successors: Vec::new(),
                }
            })
            .collect();
        for alternative in alternatives {
            let step = index[&ProcedureTemplateStepKey {
                parent_template_namespace_id: alternative
                    .get_column::<procedure_template_step_alternatives::parent_template_namespace_id>(),
                parent_template_id: alternative
                    .get_column::<procedure_template_step_alternatives::parent_template_id>(),
                namespace_id: alternative
                    .get_column::<procedure_template_step_alternatives::step_namespace_id>(),
                id: alternative.get_column::<procedure_template_step_alternatives::step_id>(),
            }];
            steps[step].alternatives.push(alternative);
        }
        for edge in edges {
            let predecessor = index[&ProcedureTemplateStepKey {
                parent_template_namespace_id:
                    edge.get_column::<procedure_template_step_edges::parent_template_namespace_id>(),
                parent_template_id: edge
                    .get_column::<procedure_template_step_edges::parent_template_id>(),
                namespace_id: edge
                    .get_column::<procedure_template_step_edges::predecessor_step_namespace_id>(),
                id: edge.get_column::<procedure_template_step_edges::predecessor_step_id>(),
            }];
            let successor = index[&ProcedureTemplateStepKey {
                parent_template_namespace_id:
                    edge.get_column::<procedure_template_step_edges::parent_template_namespace_id>(),
                parent_template_id: edge
                    .get_column::<procedure_template_step_edges::parent_template_id>(),
                namespace_id: edge
                    .get_column::<procedure_template_step_edges::successor_step_namespace_id>(),
                id: edge.get_column::<procedure_template_step_edges::successor_step_id>(),
            }];
            steps[predecessor].successors.push(successor);
            steps[successor].predecessors.push(predecessor);
        }
        for binding in bindings {
            let step = index[&ProcedureTemplateStepKey {
                parent_template_namespace_id: binding
                    .get_column::<procedure_template_slot_bindings::parent_template_namespace_id>(),
                parent_template_id: binding
                    .get_column::<procedure_template_slot_bindings::parent_template_id>(),
                namespace_id: binding
                    .get_column::<procedure_template_slot_bindings::step_namespace_id>(),
                id: binding.get_column::<procedure_template_slot_bindings::step_id>(),
            }];
            steps[step].bindings.push(binding);
        }
        for parameter in parameters {
            let step = index[&ProcedureTemplateStepKey {
                parent_template_namespace_id: parameter
                    .get_column::<procedure_template_step_parameters::parent_template_namespace_id>(),
                parent_template_id: parameter
                    .get_column::<procedure_template_step_parameters::parent_template_id>(),
                namespace_id: parameter
                    .get_column::<procedure_template_step_parameters::step_namespace_id>(),
                id: parameter.get_column::<procedure_template_step_parameters::step_id>(),
            }];
            steps[step].parameters.push(parameter);
        }
        for step in &mut steps {
            step.predecessors.sort_unstable();
            step.successors.sort_unstable();
            step.alternatives.sort_unstable_by_key(|alternative| {
                (
                    alternative.get_column::<procedure_template_step_alternatives::position>(),
                    alternative.key(),
                )
            });
            step.bindings.sort_unstable_by_key(child_slot);
            step.parameters.sort_unstable_by_key(|parameter| {
                ProcedureTemplateParameterKey {
                    procedure_template_namespace_id: parameter
                        .get_column::<procedure_template_step_parameters::child_template_namespace_id>(),
                    procedure_template_id: parameter
                        .get_column::<procedure_template_step_parameters::child_template_id>(),
                    namespace_id: parameter
                        .get_column::<procedure_template_step_parameters::parameter_namespace_id>(
                    ),
                    id: parameter.get_column::<procedure_template_step_parameters::parameter_id>(),
                }
            });
        }
        Self { steps }
    }

    /// Whether the template runs no step.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.steps.is_empty()
    }

    /// The steps in `position` order.
    #[must_use]
    pub fn steps(&self) -> &[StepNode] {
        &self.steps
    }

    /// The steps that complete before `step` starts.
    pub fn predecessors<'graph>(
        &'graph self,
        step: &'graph StepNode,
    ) -> impl Iterator<Item = &'graph StepNode> {
        step.predecessors.iter().map(|&index| &self.steps[index])
    }

    /// The steps that start after `step` completes.
    pub fn successors<'graph>(
        &'graph self,
        step: &'graph StepNode,
    ) -> impl Iterator<Item = &'graph StepNode> {
        step.successors.iter().map(|&index| &self.steps[index])
    }

    /// The steps waiting on no other step, of which a template may have
    /// several.
    pub fn roots(&self) -> impl Iterator<Item = &StepNode> {
        self.steps.iter().filter(|step| step.predecessors.is_empty())
    }

    /// The steps no other step waits on.
    pub fn sinks(&self) -> impl Iterator<Item = &StepNode> {
        self.steps.iter().filter(|step| step.successors.is_empty())
    }

    /// Whether the steps form one chain, each waiting on the one before it.
    #[must_use]
    pub fn is_simple_path(&self) -> bool {
        self.roots().count() <= 1
            && self
                .steps
                .iter()
                .all(|step| step.predecessors.len() <= 1 && step.successors.len() <= 1)
    }
}
