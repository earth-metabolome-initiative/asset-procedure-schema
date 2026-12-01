# APS procedure templates — eight issues for discussion

In the Asset Procedure Schema (APS), a **slot** is a named place in a reusable procedure template. It says what kind of asset belongs there, what role it plays, and how many may fill it. A weighing template has a slot for the item and another for the scale. A run records which item and which scale were used. See the [slot definition][slots] and [weighing example][weighing].

**Scope.** These findings concern the archived `procedure-slot-model` branch of [PR #8][pr], with schema references pinned to `e62263c`. Item 1 was demonstrated by a database test. Items 2–8 distinguish rules visible in the schema from requirements proposed for discussion. The investigation did not establish whether other branches share these behaviors.

1. **Pair each sample with its actual container.** One run placed sample A in tube X and sample B in tube Y. The [placement query][placements] reported all four combinations, including A in Y and B in X. A regression test reproduced this on `procedure-slot-model`. With the proposed fix it verified exactly two placements and that retrieval ended only the matching stays. The test and fix were explicitly parked on the local branch `deferred/container-pairing` at `f46151b464`, in `tests/behaviour/placement_cardinality.sql` and the associated schema changes. Adoption was deferred.

2. **Distinguish “both, in either order” from “exactly one.”** After preparation, a procedure might require both weighing and photographing, or it might require a choice between them. [Step dependencies][edges] say which step must finish first. Making two steps optional allows both or neither. The proposed requirement is to express an exclusive choice while preserving ordinary order-independent work. Its representation was left undecided.

3. **Validate formulas that pass values between steps.** A child step might need half the volume entered for its parent run. The archived [step parameter settings][parameters] accept fixed values. The proposal is to validate supported formulas when defining the template, bind the run’s actual values, and require a determinate result before using it. [`sqlparser-expr-eval`][evaluator] can return exact values for supported expressions. A formula may legitimately give different answers across runs.

4. **Count repeated steps toward the batch total.** Two samples enter a batch. “Make one extract” runs once per sample, yielding two extracts altogether. APS [supports one repetition per asset][repeat], but its [publication check][capacity] compares the maximum from *one repetition* with the maximum for the *whole batch*. For limits of one and two, the rule rejects the template. This conclusion comes from reading the rule. The proposal is to account for repetitions without weakening the promise of one extract per run.

5. **Relate output counts to actual input counts.** “Accept one to ten samples and return one result per sample” is stronger than setting both [slot limits][slots] to one through ten. Those limits alone admit ten samples and one result. Decide whether a template must enforce the relationship even when the work happens in a single step.

6. **Trace each output to its source.** Even a correct total of two extracts does not say which came from sample A. [Run records][assets] identify participating assets and their slots. Separate child runs can preserve the link when the work genuinely divides that way. Decide whether one indivisible run must also record individual source-to-result links. This answers a different question from which tube held the extract.

7. **Express time windows between steps.** “Photograph after preparation” permits a photograph the next day. “Photograph within ten minutes of finishing preparation” rules that out. The [step dependency][edges] expresses precedence. Decide whether a template must also specify an enforceable time window and the event that starts its clock.

8. **Separate recording a deviation from accepting a run.** The [run-value rule][deviations] allows an out-of-range measurement to be recorded with an explanation. The observation remains valuable even if the result is unacceptable. Decide whether the template author should be able to specify which deviations prevent the run from being accepted as successful.

[pr]: https://github.com/earth-metabolome-initiative/asset-procedure-schema/pull/8
[slots]: https://github.com/earth-metabolome-initiative/asset-procedure-schema/blob/e62263c99decb8968af42840f67f4a7a96657a18/sql/core-schema/004-procedure-templates/up.sql#L43-L82
[weighing]: https://github.com/earth-metabolome-initiative/asset-procedure-schema/blob/e62263c99decb8968af42840f67f4a7a96657a18/sql/shared-schema/004-shared-procedures/001-weighing-procedures/up.sql#L12-L34
[placements]: https://github.com/earth-metabolome-initiative/asset-procedure-schema/blob/e62263c99decb8968af42840f67f4a7a96657a18/sql/shared-schema/004-shared-procedures/019-containment/up.sql#L102-L111
[edges]: https://github.com/earth-metabolome-initiative/asset-procedure-schema/blob/e62263c99decb8968af42840f67f4a7a96657a18/sql/core-schema/004-procedure-templates/up.sql#L89-L149
[parameters]: https://github.com/earth-metabolome-initiative/asset-procedure-schema/blob/e62263c99decb8968af42840f67f4a7a96657a18/sql/core-schema/004-procedure-templates/up.sql#L222-L300
[evaluator]: https://github.com/connetto-rs/sqlparser-expr-eval/blob/46deb4392399a9658ac504ad39fd32556d4f9475/README.md
[repeat]: https://github.com/earth-metabolome-initiative/asset-procedure-schema/blob/e62263c99decb8968af42840f67f4a7a96657a18/sql/core-schema/004-procedure-templates/up.sql#L89-L120
[capacity]: https://github.com/earth-metabolome-initiative/asset-procedure-schema/blob/e62263c99decb8968af42840f67f4a7a96657a18/sql/core-schema/004-procedure-templates/up.sql#L363-L373
[assets]: https://github.com/earth-metabolome-initiative/asset-procedure-schema/blob/e62263c99decb8968af42840f67f4a7a96657a18/sql/core-schema/005-procedures/up.sql#L86-L142
[deviations]: https://github.com/earth-metabolome-initiative/asset-procedure-schema/blob/e62263c99decb8968af42840f67f4a7a96657a18/sql/core-schema/005-procedures/up.sql#L791-L820
