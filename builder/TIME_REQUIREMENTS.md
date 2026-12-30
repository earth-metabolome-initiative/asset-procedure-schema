# Time Report for APS Generation

The total time spent on all tasks was 5 minutes.
The slowest task was `Schema Validation` which took 5 minutes, 15 seconds, 594 ms, 197 µs and 579 ns (92.76% of all time).

| name                               | time                                             | percentage |
|------------------------------------|--------------------------------------------------|------------|
| Database Introspection             | 4 seconds, 376 ms, 181 µs and 408 ns             | 1.29%      |
| Schema Validation                  | 5 minutes, 15 seconds, 594 ms, 197 µs and 579 ns | 92.76%     |
| SQL Workspace Generation           | 19 seconds, 193 ms, 353 µs and 666 ns            | 5.64%      |
| TOML Formatting                    | 364 ms, 253 µs and 465 ns                        | 0.11%      |
| Code Formatting (1)                | 687 ms, 858 µs and 398 ns                        | 0.20%      |
| Workspace Dependency Visualization | 13 ms, 551 µs and 375 ns                         | 0.00%      |
| DAG Structure Visualization        | 9 ms, 98 µs and 728 ns                           | 0.00%      |

## Time Report for SQL Workspace Generation

The total time spent on all tasks was 19 seconds.
The slowest task was `writing_crate_lib` which took 16 seconds, 795 ms, 957 µs and 977 ns (87.51% of all time).

| name                                                       | time                                  | percentage |
|------------------------------------------------------------|---------------------------------------|------------|
| workspace_rustfmt                                          | 93 µs and 827 ns                      | 0.00%      |
| writing_enum_crate                                         | 339 ms, 246 µs and 266 ns             | 1.77%      |
| writing_crate_toml                                         | 666 ms, 945 µs and 231 ns             | 3.47%      |
| writing_crate_lib                                          | 16 seconds, 795 ms, 957 µs and 977 ns | 87.51%     |
| writing_sink_crate_toml                                    | 414 µs and 473 ns                     | 0.00%      |
| writing_sink_crate_lib                                     | 937 ms, 753 µs and 896 ns             | 4.89%      |
| writing_sink_crate_toml_aps-dag-connetto_durable_instances | 45 µs and 106 ns                      | 0.00%      |
| writing_sink_crate_lib_aps-dag-connetto_durable_instances  | 16 ms, 177 µs and 448 ns              | 0.08%      |
| writing_sink_crate_toml_aps-dag-connetto_sync_events       | 41 µs and 719 ns                      | 0.00%      |
| writing_sink_crate_lib_aps-dag-connetto_sync_events        | 16 ms, 623 µs and 10 ns               | 0.09%      |
| writing_sink_crate_toml_aps-dag-grantees                   | 316 µs and 639 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-grantees                    | 24 ms, 233 µs and 916 ns              | 0.13%      |
| writing_sink_crate_toml_aps-dag-login_sessions             | 38 µs and 543 ns                      | 0.00%      |
| writing_sink_crate_lib_aps-dag-login_sessions              | 15 ms, 234 µs and 516 ns              | 0.08%      |
| writing_sink_crate_toml_aps-dag-resources                  | 327 µs and 19 ns                      | 0.00%      |
| writing_sink_crate_lib_aps-dag-resources                   | 24 ms, 89 µs and 314 ns               | 0.13%      |
| writing_sink_crate_toml_aps-dag-users                      | 139 µs and 985 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-users                       | 18 ms, 666 µs and 804 ns              | 0.10%      |
| writing_sink_crate_toml_aps-dag-value_declarations         | 142 µs and 299 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-value_declarations          | 18 ms, 643 µs and 690 ns              | 0.10%      |
| writing_sink_crate_toml_aps-dag-values                     | 127 µs and 601 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-values                      | 20 ms, 350 µs and 677 ns              | 0.11%      |
| workspace_toml                                             | 297 ms, 743 µs and 710 ns             | 1.55%      |
