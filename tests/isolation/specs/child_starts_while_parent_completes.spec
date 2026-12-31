# T564
setup { CALL tools.laboratory(); CALL tools.client(); }
setup { SELECT tools.run(2, 5), tools.hold(20, 2, 51, 1); }
teardown { CALL tools.clear(); }

session first
setup { CALL tools.client(); }
step start_begin { BEGIN ISOLATION LEVEL READ COMMITTED; }
step start { SELECT tools.run(3, 1, 2, 51); }
step start_commit { COMMIT; }

session second
setup { CALL tools.client(); }
step complete_begin { BEGIN ISOLATION LEVEL READ COMMITTED; }
step complete { SELECT tools.complete(2); }
step complete_commit { COMMIT; }

session observer
setup { CALL tools.client(); }
step invariant { SELECT run.id, run.status_id FROM procedures run WHERE run.root_procedure_id = tools.u('cc', 2) ORDER BY run.id; }

permutation start_begin start complete_begin complete start_commit complete_commit invariant
permutation complete_begin complete start_begin start complete_commit start_commit invariant
