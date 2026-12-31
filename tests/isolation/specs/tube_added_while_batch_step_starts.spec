# T560
setup { CALL tools.laboratory(); CALL tools.client(); }
setup { SELECT tools.run(10 + tube, 1, 1, 21, tube), tools.hold(10 + tube, 10 + tube, 11, tube), tools.complete(10 + tube) FROM generate_series(1, 2) tube; }
teardown { CALL tools.clear(); }

session first
setup { CALL tools.client(); }
step add_begin { BEGIN ISOLATION LEVEL READ COMMITTED; }
step add { SELECT tools.gather(2, 1, 21, 3, 2); }
step add_commit { COMMIT; }

session second
setup { CALL tools.client(); }
step start_begin { BEGIN ISOLATION LEVEL READ COMMITTED; }
step start { SELECT tools.run(2, 1, 1, 22, 1), tools.hold(20, 2, 11, 1); }
step start_commit { COMMIT; }

session observer
setup { CALL tools.client(); }
step invariant { SELECT step_id, asset_id, situation_id FROM sample_step_states ORDER BY step_id, asset_id; }

permutation add_begin add start_begin start add_commit start_commit invariant
permutation start_begin start add_begin add start_commit add_commit invariant
