# T567
setup { CALL tools.laboratory(); CALL tools.client(); }
teardown { CALL tools.clear(); }

session first
setup { CALL tools.client(); }
step skip_begin { BEGIN ISOLATION LEVEL READ COMMITTED; }
step skip { SELECT tools.skip(1, 1, 21, 1); }
step skip_commit { COMMIT; }

session second
setup { CALL tools.client(); }
step start_begin { BEGIN ISOLATION LEVEL READ COMMITTED; }
step start { SELECT tools.run(2, 1, 1, 21, 1), tools.hold(20, 2, 11, 1); }
step start_commit { COMMIT; }

session observer
setup { CALL tools.client(); }
step invariant { SELECT asset_id, situation_id FROM sample_step_states WHERE step_id = tools.u('b3', 21) ORDER BY asset_id; }

permutation skip_begin skip start_begin start skip_commit start_commit invariant
permutation start_begin start skip_begin skip start_commit skip_commit invariant
