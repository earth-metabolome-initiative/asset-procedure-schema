# T555
setup { CALL tools.laboratory(); SELECT tools.draft(); CALL tools.client(); }
teardown { CALL tools.clear(); }

session first
setup { CALL tools.client(); }
step read_begin { BEGIN ISOLATION LEVEL READ COMMITTED; }
step read { SELECT tools.read(9, 8, 8, 'humidity'); }
step read_commit { COMMIT; }

session second
setup { CALL tools.client(); }
step publish_begin { BEGIN ISOLATION LEVEL READ COMMITTED; }
step publish { SELECT tools.publish(8); }
step publish_commit { COMMIT; }

session observer
setup { CALL tools.client(); }
step invariant { SELECT template.state_id, (SELECT count(*) FROM procedure_template_rule_reads written WHERE written.procedure_template_id = template.id) AS reads FROM procedure_templates template WHERE template.id = tools.u('cb', 8); }

permutation read_begin read publish_begin publish read_commit publish_commit invariant
permutation publish_begin publish read_begin read publish_commit read_commit invariant
