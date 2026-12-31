# T568
setup { CALL tools.laboratory(); CALL tools.client(); }
teardown { CALL tools.clear(); }

session first
setup { CALL tools.client(); }
step fail_begin { BEGIN ISOLATION LEVEL READ COMMITTED; }
step fail { SELECT tools.fail(1, 1, 21, 1); }
step fail_commit { COMMIT; }

session second
setup { CALL tools.client(); }
step start_begin { BEGIN ISOLATION LEVEL READ COMMITTED; }
step start { SELECT tools.run(2, 1, 1, 21, 1), tools.hold(20, 2, 11, 1); }
step start_commit { COMMIT; }

session observer
setup { CALL tools.client(); }
step invariant { SELECT asset_id, situation_id FROM sample_step_states WHERE step_id = tools.u('b3', 21) ORDER BY asset_id; }

permutation fail_begin fail start_begin start fail_commit start_commit invariant
permutation start_begin start fail_begin fail start_commit fail_commit invariant
