# T557
setup { CALL tools.laboratory(); SELECT tools.draft(); CALL tools.client(); }
teardown { CALL tools.clear(); }

session first
setup { CALL tools.client(); }
step require_begin { BEGIN ISOLATION LEVEL READ COMMITTED; }
step require { SELECT tools.forbid_origin(8, 8, 83, 11); }
step require_commit { COMMIT; }

session second
setup { CALL tools.client(); }
step publish_begin { BEGIN ISOLATION LEVEL READ COMMITTED; }
step publish { SELECT tools.publish(8); }
step publish_commit { COMMIT; }

session observer
setup { CALL tools.client(); }
step invariant { SELECT template.state_id, (SELECT count(*) FROM procedure_template_origin_requirements written WHERE written.procedure_template_id = template.id) AS requirements FROM procedure_templates template WHERE template.id = tools.u('cb', 8); }

permutation require_begin require publish_begin publish require_commit publish_commit invariant
permutation publish_begin publish require_begin require publish_commit require_commit invariant
