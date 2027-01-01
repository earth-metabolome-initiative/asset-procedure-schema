# Changelog

All notable changes to this project will be documented in this file.

## Unreleased

* Introduced the core tables for assets and procedures previously used internally in EMI projects.

* Rebuilt the core schema on the `resources` of `connetto-schema`, with row level security on every asset, template and procedure table.
* Procedure templates are versioned blueprints that freeze on publish and declare slots, composite steps, slot bindings with child and parent roles, repeated steps and typed parameters.
* Procedures run a published template, record the assets filling each slot, parameter values and step runs, and check that an asset exists for the whole time a procedure uses it.
* A step of a run can be skipped, and skipping a required step records the deviation with its reason. Every procedure names the root procedure of its run.
* Shared assets and shared procedures are ported to the slot model.
* A slot can name the slot of its template whose assets it is placed into or retrieved from. Container occupancy and capacity follow these links for every template, and a compatibility rule must admit each linked pair.
* Every asset keeps a ledger of the runs that produce, consume, place or retrieve it, readable by its readers, and container occupancy records each placement with the compatibility rule it counts against. Lifetime, whereabouts and capacity checks read these ledgers, so they hold across projects without revealing other projects' runs.
* A run's performer can only be the user who names them, and an in-progress or completed run that uses an asset cannot be deleted.
* A compatibility rule or volumetric container model is frozen once a template or run relies on it.
* Whoever reads a model reads its ancestors and their rules, and whoever reads a template reads the child templates its steps run.
* The compatibility rules of an organization neither admit a holder slot nor count a placement of a caller it blocks.
* APS rows follow their `resources` project parent and archive state through cascading keys.
* Only a resource of kind `ownable` owns a value declaration or a value.
* A number parameter of a catalog function states its unit rule and whether its argument is on a ratio scale, and a number result states its unit rule.
* A variable that reads or writes a property has the kind and unit of that property, which belongs to the model line of its asset variable. A template reads properties into locals and writes only properties of assets.
* An origin requirement constrains an input of its template by a variable of another template its author reads, and its conditions compare variables of those two templates.
* A derived variable that instructs an input has the kind of that input, and an input has at most one.
* Every version of a procedure template keeps the first version of the version it follows.
* Publishing a procedure template walks every path through its steps and refuses a rule or an output that would find no value on one of them, naming that path.
* A call binding names the output it binds when that output may end without a value.
* Publishing a procedure template refuses a step over a collection with no failure statement, an output holding one value per element of an inner loop, and a chain of more than four calls.
* A published procedure template keeps its variables, choices, rules, bindings, statements, constraints and origin requirements.
* Publishing a procedure template refuses a step that can never meet an origin requirement of its input, naming the step, the input and the cause.
* A run records versions of its values, which stay as recorded, and a client reads and writes them.
* A run reads the values of its frame, those handed up by the runs it calls included, through `frame_values`.
* A completed run holds every output that is neither nullable nor defaulted.
* A model freezes its property values once a published template names it or a run uses it or an asset of it. A property of an asset holds from a date.
* A run reads properties at its start and writes properties of its assets at its end.
* A recorded asset may be known by its model alone and named once while the run is open, which names it in the runs sharing it too.
* An asset is produced by one run, and `asset_sources` lists what each product was made from.
* A recorded collection changes by a new version, which keeps every sample already worked on.
* A run of a step over a collection takes one asset of it, or a load of several listed in `procedure_load_samples`, each at its own pass. `sample_step_states` tells where each asset stands at each step.
* A run starts only on assets that closed the steps before, are in no other run of that step and follow their passes in order. A step can wait for its whole batch.
* A load holds at most the maximum of its variable, and completes below the minimum only with a deviation, or not at all where a shortfall fails the run.
* A parent run completes once every asset of its batches closed or failed at each required step.
* A corrected value follows the version before it and states its reason. `procedure_decision_evaluations` records how a decision that read the old version comes out on the new one, and a changed outcome needs a reason and the confirmation of a writer.
* `instructed_values` tells what a call instructed for each input its run recorded, and whether the recorded value deviates beyond the tolerance.
* A completed run holds no current value outside a strict range without a reason in `value_deviations`.
* A sample enters an alternative step by the branch its decision chose, and a skipped sample enters no run of the step.
* A decision records the outcome its rule proposed and needs a reason where it differs. Without a proposal it needs a reason and a read left unwritten.
* `procedure_decision_inputs` records what a rule read, and `procedure_decision_flags` lists the decisions a later value puts in question.
* A writer of a run ends a step for the assets still ready at it, giving a reason in `procedure_step_stops`. An ended asset failed at the step, and `procedure_stop_reversals` returns it until the step that takes the failed assets closed for it or the run closed.
* The step a failure statement names takes only the assets that failed at a step it answers, and an asset that failed goes on to no later step.
* A step over a collection is skipped by a decision per asset. Skipping a required step, or an optional one that already ran for the asset, needs a note.
* A failure is decided again by a following attempt, and a failure decided by hand states a note.
* The outcomes, inputs and evaluations of a decision and the reversal of a stop name the run they belong to.
* An asset model has one drawing per view of `drawing_views`, with `front` among them once it has any. `asset_model_views` lists the views of a model, all taken from its nearest ancestor that has drawings when it has none.
* `drawing_materials` lists the materials a drawing may name, with how a procedure animation breaks and mixes each.
* The catalog holds the functions `at_least`, `at_most`, `equals`, `same_asset`, `is_asset`, `descends_from` and `within_capacity` for constraints and origin conditions, and `mean_of`, `sum` and `product` for derived variables.
* Publishing a procedure template refuses a call of a catalog function whose result, arguments or units the function does not take.
* Completing a run is refused when its values break a constraint of its template. A constraint with an argument that has no value is not judged.
* A stored number is in the coherent SI unit of its declared unit, and an origin condition compares stored numbers.
* `drawing_poses` holds where everything lies at the end of each lab scene, found by a digest of what the scenes read. A writer asks for missing ones in `drawing_pose_requests`, and the role `pose_service` alone stores them.
