# Time Report for APS Generation

The total time spent on all tasks was 5 minutes.
The slowest task was `Schema Validation` which took 3 minutes, 37 seconds, 638 ms, 810 µs and 429 ns (70.47% of all time).

| name                               | time                                             | percentage |
|------------------------------------|--------------------------------------------------|------------|
| Database Introspection             | 9 seconds, 275 ms, 30 µs and 656 ns              | 3.00%      |
| Schema Validation                  | 3 minutes, 37 seconds, 638 ms, 810 µs and 429 ns | 70.47%     |
| SQL Workspace Generation           | 19 seconds, 35 ms, 27 µs and 657 ns              | 6.16%      |
| TOML Formatting                    | 123 ms, 432 µs and 602 ns                        | 0.04%      |
| Code Formatting (1)                | 678 ms, 364 µs and 603 ns                        | 0.22%      |
| Clippy Fixes                       | 1 minute, 1 second, 385 ms, 994 µs and 224 ns    | 19.88%     |
| Code Formatting (2)                | 677 ms, 4 µs and 609 ns                          | 0.22%      |
| Workspace Dependency Visualization | 13 ms, 550 µs and 887 ns                         | 0.00%      |
| DAG Structure Visualization        | 8 ms, 916 µs and 837 ns                          | 0.00%      |

## Time Report for SQL Workspace Generation

The total time spent on all tasks was 19 seconds.
The slowest task was `writing_crate_lib` which took 16 seconds, 805 ms, 775 µs and 249 ns (88.29% of all time).

| name                                                       | time                                  | percentage |
|------------------------------------------------------------|---------------------------------------|------------|
| workspace_rustfmt                                          | 53 µs and 401 ns                      | 0.00%      |
| writing_enum_crate                                         | 342 ms, 57 µs and 67 ns               | 1.80%      |
| writing_crate_toml                                         | 559 ms, 223 µs and 47 ns              | 2.94%      |
| writing_crate_lib                                          | 16 seconds, 805 ms, 775 µs and 249 ns | 88.29%     |
| writing_sink_crate_toml                                    | 337 µs and 37 ns                      | 0.00%      |
| writing_sink_crate_lib                                     | 958 ms, 956 µs and 384 ns             | 5.04%      |
| writing_sink_crate_toml_aps-dag-connetto_durable_instances | 61 µs and 316 ns                      | 0.00%      |
| writing_sink_crate_lib_aps-dag-connetto_durable_instances  | 17 ms, 758 µs and 471 ns              | 0.09%      |
| writing_sink_crate_toml_aps-dag-connetto_sync_events       | 46 µs and 518 ns                      | 0.00%      |
| writing_sink_crate_lib_aps-dag-connetto_sync_events        | 16 ms, 845 µs and 355 ns              | 0.09%      |
| writing_sink_crate_toml_aps-dag-grantees                   | 215 µs and 618 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-grantees                    | 26 ms, 738 µs and 467 ns              | 0.14%      |
| writing_sink_crate_toml_aps-dag-login_sessions             | 40 µs and 868 ns                      | 0.00%      |
| writing_sink_crate_lib_aps-dag-login_sessions              | 15 ms, 907 µs and 332 ns              | 0.08%      |
| writing_sink_crate_toml_aps-dag-resources                  | 231 µs and 768 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-resources                   | 24 ms, 397 µs and 932 ns              | 0.13%      |
| writing_sink_crate_toml_aps-dag-users                      | 96 µs and 592 ns                      | 0.00%      |
| writing_sink_crate_lib_aps-dag-users                       | 20 ms, 631 µs and 432 ns              | 0.11%      |
| writing_sink_crate_toml_aps-dag-value_declarations         | 113 µs and 495 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-value_declarations          | 21 ms, 23 µs and 764 ns               | 0.11%      |
| writing_sink_crate_toml_aps-dag-values                     | 98 µs and 296 ns                      | 0.00%      |
| writing_sink_crate_lib_aps-dag-values                      | 17 ms, 116 µs and 27 ns               | 0.09%      |
| workspace_toml                                             | 207 ms, 302 µs and 221 ns             | 1.09%      |
