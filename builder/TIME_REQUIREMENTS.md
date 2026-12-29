# Time Report for APS Generation

The total time spent on all tasks was 7 minutes.
The slowest task was `Schema Validation` which took 6 minutes, 30 seconds, 395 ms, 687 µs and 120 ns (92.67% of all time).

| name                               | time                                             | percentage |
|------------------------------------|--------------------------------------------------|------------|
| Database Introspection             | 4 seconds, 498 ms, 416 µs and 976 ns             | 1.07%      |
| Schema Validation                  | 6 minutes, 30 seconds, 395 ms, 687 µs and 120 ns | 92.67%     |
| SQL Workspace Generation           | 17 seconds, 290 ms, 796 µs and 336 ns            | 4.10%      |
| TOML Formatting                    | 224 ms, 386 µs and 513 ns                        | 0.05%      |
| Code Formatting (1)                | 698 ms, 678 µs and 775 ns                        | 0.17%      |
| Clippy Fixes                       | 7 seconds, 487 ms, 857 µs and 764 ns             | 1.78%      |
| Code Formatting (2)                | 670 ms, 596 µs and 953 ns                        | 0.16%      |
| Workspace Dependency Visualization | 12 ms, 447 µs and 286 ns                         | 0.00%      |
| DAG Structure Visualization        | 9 ms, 170 µs and 343 ns                          | 0.00%      |

## Time Report for SQL Workspace Generation

The total time spent on all tasks was 17 seconds.
The slowest task was `writing_crate_lib` which took 15 seconds, 271 ms, 140 µs and 915 ns (88.32% of all time).

| name                                                       | time                                  | percentage |
|------------------------------------------------------------|---------------------------------------|------------|
| workspace_rustfmt                                          | 45 µs and 95 ns                       | 0.00%      |
| writing_enum_crate                                         | 338 ms, 548 µs and 603 ns             | 1.96%      |
| writing_crate_toml                                         | 472 ms, 145 µs and 459 ns             | 2.73%      |
| writing_crate_lib                                          | 15 seconds, 271 ms, 140 µs and 915 ns | 88.32%     |
| writing_sink_crate_toml                                    | 323 µs and 451 ns                     | 0.00%      |
| writing_sink_crate_lib                                     | 893 ms, 321 µs and 931 ns             | 5.17%      |
| writing_sink_crate_toml_aps-dag-connetto_durable_instances | 61 µs and 697 ns                      | 0.00%      |
| writing_sink_crate_lib_aps-dag-connetto_durable_instances  | 15 ms, 187 µs and 836 ns              | 0.09%      |
| writing_sink_crate_toml_aps-dag-connetto_sync_events       | 28 µs and 614 ns                      | 0.00%      |
| writing_sink_crate_lib_aps-dag-connetto_sync_events        | 14 ms, 919 µs and 248 ns              | 0.09%      |
| writing_sink_crate_toml_aps-dag-grantees                   | 249 µs and 712 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-grantees                    | 20 ms, 823 µs and 147 ns              | 0.12%      |
| writing_sink_crate_toml_aps-dag-login_sessions             | 22 µs and 282 ns                      | 0.00%      |
| writing_sink_crate_lib_aps-dag-login_sessions              | 14 ms, 160 µs and 785 ns              | 0.08%      |
| writing_sink_crate_toml_aps-dag-resources                  | 209 µs and 386 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-resources                   | 20 ms, 56 µs and 779 ns               | 0.12%      |
| writing_sink_crate_toml_aps-dag-users                      | 69 µs and 992 ns                      | 0.00%      |
| writing_sink_crate_lib_aps-dag-users                       | 17 ms, 79 µs and 251 ns               | 0.10%      |
| writing_sink_crate_toml_aps-dag-value_declarations         | 158 µs and 850 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-value_declarations          | 17 ms, 82 µs and 257 ns               | 0.10%      |
| writing_sink_crate_toml_aps-dag-values                     | 89 µs and 118 ns                      | 0.00%      |
| writing_sink_crate_lib_aps-dag-values                      | 17 ms, 405 µs and 497 ns              | 0.10%      |
| workspace_toml                                             | 177 ms, 666 µs and 431 ns             | 1.03%      |
