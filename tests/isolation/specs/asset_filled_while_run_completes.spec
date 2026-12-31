# T563
setup { CALL tools.laboratory(); CALL tools.client(); }
setup { SELECT tools.run(2, 1), tools.hold(20, 2, 11, NULL); }
teardown { CALL tools.clear(); }

session first
setup { CALL tools.client(); }
step fill_begin { BEGIN ISOLATION LEVEL READ COMMITTED; }
step fill { SELECT tools.fill(20, 1); }
step fill_commit { COMMIT; }

session second
setup { CALL tools.client(); }
step complete_begin { BEGIN ISOLATION LEVEL READ COMMITTED; }
step complete { SELECT tools.complete(2); }
step complete_commit { COMMIT; }

session observer
setup { CALL tools.client(); }
step invariant { SELECT run.status_id, held.bound_asset_id FROM procedures run JOIN values held ON held.resource_id = run.id WHERE run.id = tools.u('cc', 2); }

permutation fill_begin fill complete_begin complete fill_commit complete_commit invariant
permutation complete_begin complete fill_begin fill complete_commit fill_commit invariant
