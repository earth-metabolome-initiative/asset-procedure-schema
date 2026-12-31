# T554
setup { CALL tools.laboratory(); SELECT tools.draft(); CALL tools.client(); }
teardown { CALL tools.clear(); }

session first
setup { CALL tools.client(); }
step bind_begin { BEGIN ISOLATION LEVEL READ COMMITTED; }
step bind { SELECT tools.bind(82, 81, 12, 82); }
step bind_commit { COMMIT; }

session second
setup { CALL tools.client(); }
step publish_begin { BEGIN ISOLATION LEVEL READ COMMITTED; }
step publish { SELECT tools.publish(8); }
step publish_commit { COMMIT; }

session observer
setup { CALL tools.client(); }
step invariant { SELECT template.state_id, (SELECT count(*) FROM procedure_template_call_bindings written WHERE written.parent_template_id = template.id) AS bindings FROM procedure_templates template WHERE template.id = tools.u('cb', 8); }

permutation bind_begin bind publish_begin publish bind_commit publish_commit invariant
permutation publish_begin publish bind_begin bind publish_commit bind_commit invariant
