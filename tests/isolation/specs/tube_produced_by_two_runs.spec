# T565
setup { CALL tools.laboratory(); CALL tools.client(); }
setup { SELECT tools.run(2, 3), tools.run(3, 3); }
teardown { CALL tools.clear(); }

session first
setup { CALL tools.client(); }
step first_begin { BEGIN ISOLATION LEVEL READ COMMITTED; }
step first_produce { SELECT tools.hold(20, 2, 31, 3); SET CONSTRAINTS ALL IMMEDIATE; }
step first_commit { COMMIT; }

session second
setup { CALL tools.client(); }
step second_begin { BEGIN ISOLATION LEVEL READ COMMITTED; }
step second_produce { SELECT tools.hold(30, 3, 31, 3); SET CONSTRAINTS ALL IMMEDIATE; }
step second_commit { COMMIT; }

session observer
setup { CALL tools.client(); }
step invariant { SELECT resource_id, bound_asset_id FROM values WHERE storage_id = 'asset'; }

permutation first_begin first_produce second_begin second_produce first_commit second_commit invariant
