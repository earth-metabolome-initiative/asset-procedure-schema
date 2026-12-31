# T570
setup { CALL tools.laboratory(); CALL tools.client(); }
setup { SELECT tools.run(2, 5), tools.hold(20, 2, 51, NULL), tools.run(3, 1, 2, 51), tools.hold(30, 3, 11, NULL); }
teardown { CALL tools.clear(); }

session first
setup { CALL tools.client(); }
step fill_begin { BEGIN ISOLATION LEVEL READ COMMITTED; }
step fill { SELECT tools.fill(20, 1); }
step fill_commit { COMMIT; }

session second
setup { CALL tools.client(); }
step inherit_begin { BEGIN ISOLATION LEVEL READ COMMITTED; }
step inherit { SELECT tools.inherit(30, 3, 20, 2); }
step inherit_commit { COMMIT; }

session observer
setup { CALL tools.client(); }
step invariant { SELECT resource_id, bound_asset_id FROM values WHERE storage_id = 'asset' ORDER BY resource_id; }

permutation fill_begin fill inherit_begin inherit fill_commit inherit_commit invariant
permutation inherit_begin inherit fill_begin fill inherit_commit fill_commit invariant
