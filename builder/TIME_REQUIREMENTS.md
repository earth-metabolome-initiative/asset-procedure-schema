# Time Report for APS Generation

The total time spent on all tasks was 5 minutes.
The slowest task was `Schema Validation` which took 5 minutes, 12 seconds, 267 ms, 660 µs and 331 ns (89.57% of all time).

| name                               | time                                             | percentage |
|------------------------------------|--------------------------------------------------|------------|
| Database Introspection             | 5 seconds, 198 ms, 857 µs and 414 ns             | 1.49%      |
| Schema Validation                  | 5 minutes, 12 seconds, 267 ms, 660 µs and 331 ns | 89.57%     |
| SQL Workspace Generation           | 21 seconds, 48 ms, 590 µs and 833 ns             | 6.04%      |
| TOML Formatting                    | 323 ms, 46 µs and 580 ns                         | 0.09%      |
| Code Formatting (1)                | 891 ms, 168 µs and 28 ns                         | 0.26%      |
| Clippy Fixes                       | 7 seconds, 979 ms, 524 µs and 715 ns             | 2.29%      |
| Code Formatting (2)                | 878 ms, 146 µs and 755 ns                        | 0.25%      |
| Workspace Dependency Visualization | 16 ms, 168 µs and 181 ns                         | 0.00%      |
| DAG Structure Visualization        | 11 ms, 355 µs and 277 ns                         | 0.00%      |

## Time Report for SQL Workspace Generation

The total time spent on all tasks was 21 seconds.
The slowest task was `writing_crate_lib` which took 18 seconds, 569 ms, 883 µs and 138 ns (88.22% of all time).

| name                                                       | time                                  | percentage |
|------------------------------------------------------------|---------------------------------------|------------|
| workspace_rustfmt                                          | 37 µs and 571 ns                      | 0.00%      |
| writing_enum_crate                                         | 393 ms, 268 µs and 606 ns             | 1.87%      |
| writing_crate_toml                                         | 566 ms, 150 µs and 843 ns             | 2.69%      |
| writing_crate_lib                                          | 18 seconds, 569 ms, 883 µs and 138 ns | 88.22%     |
| writing_sink_crate_toml                                    | 390 µs and 869 ns                     | 0.00%      |
| writing_sink_crate_lib                                     | 1 second, 135 ms, 684 µs and 146 ns   | 5.40%      |
| writing_sink_crate_toml_aps-dag-connetto_durable_instances | 36 µs and 28 ns                       | 0.00%      |
| writing_sink_crate_lib_aps-dag-connetto_durable_instances  | 19 ms, 847 µs and 183 ns              | 0.09%      |
| writing_sink_crate_toml_aps-dag-connetto_sync_events       | 38 µs and 503 ns                      | 0.00%      |
| writing_sink_crate_lib_aps-dag-connetto_sync_events        | 17 ms, 196 µs and 334 ns              | 0.08%      |
| writing_sink_crate_toml_aps-dag-grantees                   | 300 µs and 408 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-grantees                    | 29 ms, 409 µs and 602 ns              | 0.14%      |
| writing_sink_crate_toml_aps-dag-login_sessions             | 37 µs and 732 ns                      | 0.00%      |
| writing_sink_crate_lib_aps-dag-login_sessions              | 18 ms, 202 µs and 344 ns              | 0.09%      |
| writing_sink_crate_toml_aps-dag-resources                  | 215 µs and 167 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-resources                   | 25 ms, 700 µs and 72 ns               | 0.12%      |
| writing_sink_crate_toml_aps-dag-users                      | 94 µs and 368 ns                      | 0.00%      |
| writing_sink_crate_lib_aps-dag-users                       | 21 ms, 771 µs and 780 ns              | 0.10%      |
| writing_sink_crate_toml_aps-dag-value_declarations         | 145 µs and 545 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-value_declarations          | 23 ms, 295 µs and 669 ns              | 0.11%      |
| writing_sink_crate_toml_aps-dag-values                     | 93 µs and 317 ns                      | 0.00%      |
| writing_sink_crate_lib_aps-dag-values                      | 20 ms, 382 µs and 213 ns              | 0.10%      |
| workspace_toml                                             | 206 ms, 409 µs and 395 ns             | 0.98%      |
