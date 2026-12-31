# T559
setup { CALL tools.laboratory(); CALL tools.client(); }
setup { SELECT tools.run(2, 1), tools.hold(20, 2, 11, NULL), tools.run(3, 4), tools.run(4, 5), tools.hold(40, 4, 51, NULL), tools.run(7, 1, 4, 51), tools.hold(70, 7, 11, NULL), tools.run(6, 3); }
teardown { CALL tools.clear(); }

session writer
setup { CALL tools.client(); }
step begin { BEGIN ISOLATION LEVEL REPEATABLE READ; }
step record { SELECT tools.measure(21, 2, 12, 10); }
step fill { SELECT tools.fill(20, 1); }
step complete { SELECT tools.complete(2); }
step gather { SELECT tools.gather(30, 3, 41, 2); }
step start_child { SELECT tools.run(5, 1, 4, 51); }
step start_sample { SELECT tools.run(5, 1, 1, 21, 1); }
step add { SELECT tools.gather(2, 1, 21, 3, 2); }
step skip { SELECT tools.skip(1, 1, 21, 1); }
step fail { SELECT tools.fail(1, 1, 21, 1); }
step inherit { SELECT tools.inherit(70, 7, 40, 4); }
step produce { SELECT tools.hold(60, 6, 31, 3); }
step rollback { ROLLBACK; }

permutation begin record rollback begin fill rollback begin complete rollback begin gather rollback begin start_child rollback begin start_sample rollback begin add rollback begin skip rollback begin fail rollback begin inherit rollback begin produce rollback
