# T569
setup { CALL tools.laboratory(); CALL tools.client(); }
setup { SELECT tools.run(2, 1), tools.hold(20, 2, 11, 1), tools.run(3, 6, project => tools.u('50', 2)), tools.hold(30, 3, 61, 1); }
teardown { CALL tools.clear(); }

session first
setup { CALL tools.client(); }
step weigh_begin { BEGIN ISOLATION LEVEL READ COMMITTED; }
step weigh { SELECT tools.complete(2); }
step weigh_commit { COMMIT; }

session second
setup { CALL tools.client(); }
step open_begin { BEGIN ISOLATION LEVEL READ COMMITTED; }
step open { SELECT tools.complete(3); }
step open_commit { COMMIT; }

session observer
setup { CALL tools.client(); }
step invariant { SELECT run.id, run.status_id, flag.presence_id AS flagged FROM procedures run LEFT JOIN procedure_origin_flags flag ON flag.procedure_id = run.id WHERE run.id IN (tools.u('cc', 2), tools.u('cc', 3)) ORDER BY run.id; }

permutation weigh_begin weigh open_begin open weigh_commit open_commit invariant
permutation open_begin open weigh_begin weigh open_commit weigh_commit invariant
