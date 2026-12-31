# T561
setup { CALL tools.laboratory(); CALL tools.client(); }
setup { SELECT tools.run(2, 4); }
teardown { CALL tools.clear(); }

session first
setup { CALL tools.client(); }
step gather_begin { BEGIN ISOLATION LEVEL READ COMMITTED; }
step gather { SELECT tools.gather(20, 2, 41, 2); }
step gather_one { SELECT tools.gather(20, 2, 41, 1); }
step gather_commit { COMMIT; }

session second
setup { CALL tools.client(); }
step complete_begin { BEGIN ISOLATION LEVEL READ COMMITTED; }
step complete { SELECT tools.complete(2); }
step complete_commit { COMMIT; }

session observer
setup { CALL tools.client(); }
step invariant { SELECT run.status_id, (SELECT count(*) FROM asset_collection_elements listed WHERE listed.collection_resource_id = run.id) AS tubes FROM procedures run WHERE run.id = tools.u('cc', 2); }

permutation gather_begin gather complete_begin complete gather_commit complete_commit invariant
permutation complete_begin complete gather_begin gather complete_commit gather_commit invariant
permutation gather_begin gather_one complete_begin complete gather_commit complete_commit invariant
