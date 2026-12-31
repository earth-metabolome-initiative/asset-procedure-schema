# Time Report for APS Generation

The total time spent on all tasks was 6 minutes.
The slowest task was `Schema Validation` which took 6 minutes, 25 seconds, 364 ms, 588 µs and 267 ns (93.70% of all time).

| name                               | time                                             | percentage |
|------------------------------------|--------------------------------------------------|------------|
| Database Introspection             | 4 seconds, 759 ms, 735 µs and 324 ns             | 1.16%      |
| Schema Validation                  | 6 minutes, 25 seconds, 364 ms, 588 µs and 267 ns | 93.70%     |
| SQL Workspace Generation           | 19 seconds, 943 ms, 342 µs and 771 ns            | 4.85%      |
| TOML Formatting                    | 437 ms, 299 µs and 306 ns                        | 0.11%      |
| Code Formatting (1)                | 743 ms, 720 µs and 476 ns                        | 0.18%      |
| Workspace Dependency Visualization | 13 ms, 279 µs and 534 ns                         | 0.00%      |
| DAG Structure Visualization        | 8 ms, 907 µs and 926 ns                          | 0.00%      |

## Time Report for SQL Workspace Generation

The total time spent on all tasks was 19 seconds.
The slowest task was `writing_crate_lib` which took 17 seconds, 500 ms, 77 µs and 36 ns (87.75% of all time).

| name                                                       | time                                | percentage |
|------------------------------------------------------------|-------------------------------------|------------|
| workspace_rustfmt                                          | 108 µs and 405 ns                   | 0.00%      |
| writing_enum_crate                                         | 355 ms, 223 µs and 468 ns           | 1.78%      |
| writing_crate_toml                                         | 652 ms, 805 µs and 845 ns           | 3.27%      |
| writing_crate_lib                                          | 17 seconds, 500 ms, 77 µs and 36 ns | 87.75%     |
| writing_sink_crate_toml                                    | 463 µs and 517 ns                   | 0.00%      |
| writing_sink_crate_lib                                     | 959 ms, 910 µs and 131 ns           | 4.81%      |
| writing_sink_crate_toml_aps-dag-connetto_durable_instances | 45 µs and 776 ns                    | 0.00%      |
| writing_sink_crate_lib_aps-dag-connetto_durable_instances  | 16 ms, 967 µs and 999 ns            | 0.09%      |
| writing_sink_crate_toml_aps-dag-connetto_sync_events       | 32 µs and 932 ns                    | 0.00%      |
| writing_sink_crate_lib_aps-dag-connetto_sync_events        | 16 ms, 654 µs and 837 ns            | 0.08%      |
| writing_sink_crate_toml_aps-dag-grantees                   | 299 µs and 466 ns                   | 0.00%      |
| writing_sink_crate_lib_aps-dag-grantees                    | 23 ms, 746 µs and 219 ns            | 0.12%      |
| writing_sink_crate_toml_aps-dag-login_sessions             | 42 µs and 470 ns                    | 0.00%      |
| writing_sink_crate_lib_aps-dag-login_sessions              | 17 ms, 519 µs and 282 ns            | 0.09%      |
| writing_sink_crate_toml_aps-dag-resources                  | 322 µs and 891 ns                   | 0.00%      |
| writing_sink_crate_lib_aps-dag-resources                   | 23 ms, 866 µs and 546 ns            | 0.12%      |
| writing_sink_crate_toml_aps-dag-users                      | 132 µs and 220 ns                   | 0.00%      |
| writing_sink_crate_lib_aps-dag-users                       | 19 ms, 663 µs and 187 ns            | 0.10%      |
| writing_sink_crate_toml_aps-dag-value_declarations         | 140 µs and 15 ns                    | 0.00%      |
| writing_sink_crate_lib_aps-dag-value_declarations          | 19 ms, 311 µs and 812 ns            | 0.10%      |
| writing_sink_crate_toml_aps-dag-values                     | 131 µs and 529 ns                   | 0.00%      |
| writing_sink_crate_lib_aps-dag-values                      | 18 ms, 723 µs and 831 ns            | 0.09%      |
| workspace_toml                                             | 317 ms, 153 µs and 357 ns           | 1.59%      |
