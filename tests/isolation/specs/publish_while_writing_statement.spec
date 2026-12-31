# T556
setup { CALL tools.laboratory(); SELECT tools.draft(); CALL tools.client(); }
teardown { CALL tools.clear(); }

session first
setup { CALL tools.client(); }
step state_begin { BEGIN ISOLATION LEVEL READ COMMITTED; }
step state { SELECT tools.state_step_failure(81, 81); }
step state_commit { COMMIT; }

session second
setup { CALL tools.client(); }
step publish_begin { BEGIN ISOLATION LEVEL READ COMMITTED; }
step publish { SELECT tools.publish(8); }
step publish_commit { COMMIT; }

session observer
setup { CALL tools.client(); }
step invariant { SELECT template.state_id, (SELECT count(*) FROM procedure_template_statements written WHERE written.procedure_template_id = template.id) AS statements FROM procedure_templates template WHERE template.id = tools.u('cb', 8); }

permutation state_begin state publish_begin publish state_commit publish_commit invariant
permutation publish_begin publish state_begin state publish_commit state_commit invariant
