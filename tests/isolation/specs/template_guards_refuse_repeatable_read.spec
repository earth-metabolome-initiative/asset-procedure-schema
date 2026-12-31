# T558
setup { CALL tools.laboratory(); SELECT tools.draft(); CALL tools.client(); }
teardown { CALL tools.clear(); }

session writer
setup { CALL tools.client(); }
step begin { BEGIN ISOLATION LEVEL REPEATABLE READ; }
step publish { SELECT tools.publish(8); }
step declare { SELECT tools.number(84, 8, 'humidity', 'local'); }
step add_step { SELECT tools.step(82, 8, 1, 'weigh again', 1, NULL); }
step bind { SELECT tools.bind(82, 81, 12, 82); }
step read { SELECT tools.read(9, 8, 8, 'humidity'); }
step state { SELECT tools.state_step_failure(81, 81); }
step require { SELECT tools.forbid_origin(8, 8, 83, 11); }
step rollback { ROLLBACK; }

permutation begin publish rollback begin declare rollback begin add_step rollback begin bind rollback begin read rollback begin state rollback begin require rollback
