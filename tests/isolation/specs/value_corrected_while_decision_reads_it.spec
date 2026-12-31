# T566
setup { CALL tools.laboratory(); CALL tools.client(); }
setup { SELECT tools.run(2, 7), tools.gather(2, 2, 71, 1), tools.run(3, 1, 2, 71, 1), tools.hold(30, 3, 11, 1), tools.measure(31, 3, 12, 10), tools.complete(3); }
teardown { CALL tools.clear(); }

session first
setup { CALL tools.client(); }
step correct_begin { BEGIN ISOLATION LEVEL READ COMMITTED; }
step correct { SELECT tools.measure(32, 3, 12, 11, 2); }
step correct_commit { COMMIT; }

session second
setup { CALL tools.client(); }
step decide_begin { BEGIN ISOLATION LEVEL READ COMMITTED; }
step decide { SELECT tools.repeat_step(1, 2, 71, 1, 31, 3); }
step decide_commit { COMMIT; }

session observer
setup { CALL tools.client(); }
step invariant { SELECT decision.id, decided.outcome_id, flag.value_id AS flagged_by FROM procedure_decisions decision JOIN procedure_loop_decisions decided ON decided.id = decision.id LEFT JOIN procedure_decision_flags flag ON flag.decision_id = decision.id; }

permutation correct_begin correct decide_begin decide correct_commit decide_commit invariant
permutation decide_begin decide correct_begin correct decide_commit correct_commit invariant
