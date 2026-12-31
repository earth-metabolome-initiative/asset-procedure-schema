# T562
setup { CALL tools.laboratory(); CALL tools.client(); }
setup { SELECT tools.run(2, 1), tools.hold(20, 2, 11, 1); }
teardown { CALL tools.clear(); }

session first
setup { CALL tools.client(); }
step record_begin { BEGIN ISOLATION LEVEL READ COMMITTED; }
step record { SELECT tools.measure(21, 2, 12, 10); }
step record_commit { COMMIT; }

session second
setup { CALL tools.client(); }
step complete_begin { BEGIN ISOLATION LEVEL READ COMMITTED; }
step complete { SELECT tools.complete(2); }
step complete_commit { COMMIT; }

session observer
setup { CALL tools.client(); }
step invariant { SELECT run.status_id, stored.float_value FROM procedures run LEFT JOIN values stored ON stored.resource_id = run.id AND stored.storage_id = 'float' WHERE run.id = tools.u('cc', 2); }

permutation record_begin record complete_begin complete record_commit complete_commit invariant
permutation complete_begin complete record_begin record complete_commit record_commit invariant
