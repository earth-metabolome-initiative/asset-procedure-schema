# Time Report for APS Generation

The total time spent on all tasks was 6 minutes.
The slowest task was `Schema Validation` which took 5 minutes, 49 seconds, 917 ms, 819 µs and 691 ns (93.56% of all time).

| name                               | time                                             | percentage |
|------------------------------------|--------------------------------------------------|------------|
| Database Introspection             | 4 seconds, 420 ms, 262 µs and 647 ns             | 1.18%      |
| Schema Validation                  | 5 minutes, 49 seconds, 917 ms, 819 µs and 691 ns | 93.56%     |
| SQL Workspace Generation           | 18 seconds, 751 ms, 882 µs and 483 ns            | 5.01%      |
| TOML Formatting                    | 105 ms, 629 µs and 962 ns                        | 0.03%      |
| Code Formatting (1)                | 767 ms, 934 µs and 361 ns                        | 0.21%      |
| Workspace Dependency Visualization | 12 ms, 265 µs and 617 ns                         | 0.00%      |
| DAG Structure Visualization        | 8 ms, 570 µs and 722 ns                          | 0.00%      |

## Time Report for SQL Workspace Generation

The total time spent on all tasks was 18 seconds.
The slowest task was `writing_crate_lib` which took 16 seconds, 443 ms, 61 µs and 981 ns (87.69% of all time).

| name                                                       | time                                 | percentage |
|------------------------------------------------------------|--------------------------------------|------------|
| workspace_rustfmt                                          | 61 µs and 96 ns                      | 0.00%      |
| writing_enum_crate                                         | 339 ms, 505 µs and 95 ns             | 1.81%      |
| writing_crate_toml                                         | 614 ms, 962 µs and 584 ns            | 3.28%      |
| writing_crate_lib                                          | 16 seconds, 443 ms, 61 µs and 981 ns | 87.69%     |
| writing_sink_crate_toml                                    | 486 µs and 970 ns                    | 0.00%      |
| writing_sink_crate_lib                                     | 915 ms, 719 µs and 412 ns            | 4.88%      |
| writing_sink_crate_toml_aps-dag-connetto_durable_instances | 38 µs and 422 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-connetto_durable_instances  | 15 ms, 488 µs and 910 ns             | 0.08%      |
| writing_sink_crate_toml_aps-dag-connetto_sync_events       | 44 µs and 394 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-connetto_sync_events        | 15 ms, 747 µs and 509 ns             | 0.08%      |
| writing_sink_crate_toml_aps-dag-grantees                   | 304 µs and 316 ns                    | 0.00%      |
| writing_sink_crate_lib_aps-dag-grantees                    | 25 ms, 265 µs and 262 ns             | 0.13%      |
| writing_sink_crate_toml_aps-dag-login_sessions             | 25 µs and 138 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-login_sessions              | 16 ms, 820 µs and 477 ns             | 0.09%      |
| writing_sink_crate_toml_aps-dag-resources                  | 290 µs and 900 ns                    | 0.00%      |
| writing_sink_crate_lib_aps-dag-resources                   | 24 ms, 814 µs and 219 ns             | 0.13%      |
| writing_sink_crate_toml_aps-dag-users                      | 101 µs and 532 ns                    | 0.00%      |
| writing_sink_crate_lib_aps-dag-users                       | 17 ms, 738 µs and 593 ns             | 0.09%      |
| writing_sink_crate_toml_aps-dag-value_declarations         | 125 µs and 878 ns                    | 0.00%      |
| writing_sink_crate_lib_aps-dag-value_declarations          | 18 ms, 721 µs and 771 ns             | 0.10%      |
| writing_sink_crate_toml_aps-dag-values                     | 92 µs and 164 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-values                      | 16 ms, 877 µs and 605 ns             | 0.09%      |
| workspace_toml                                             | 285 ms, 588 µs and 255 ns            | 1.52%      |
