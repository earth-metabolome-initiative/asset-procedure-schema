# Time Report for APS Generation

The total time spent on all tasks was 5 minutes.
The slowest task was `Schema Validation` which took 5 minutes, 28 seconds, 308 ms, 119 µs and 738 ns (93.05% of all time).

| name                               | time                                             | percentage |
|------------------------------------|--------------------------------------------------|------------|
| Database Introspection             | 4 seconds, 431 ms, 426 µs and 388 ns             | 1.26%      |
| Schema Validation                  | 5 minutes, 28 seconds, 308 ms, 119 µs and 738 ns | 93.05%     |
| SQL Workspace Generation           | 19 seconds, 26 ms, 100 µs and 129 ns             | 5.39%      |
| TOML Formatting                    | 368 ms, 561 µs and 671 ns                        | 0.10%      |
| Code Formatting (1)                | 683 ms, 542 µs and 270 ns                        | 0.19%      |
| Workspace Dependency Visualization | 12 ms, 27 µs and 154 ns                          | 0.00%      |
| DAG Structure Visualization        | 8 ms, 873 µs and 650 ns                          | 0.00%      |

## Time Report for SQL Workspace Generation

The total time spent on all tasks was 19 seconds.
The slowest task was `writing_crate_lib` which took 16 seconds, 679 ms, 177 µs and 249 ns (87.66% of all time).

| name                                                       | time                                  | percentage |
|------------------------------------------------------------|---------------------------------------|------------|
| workspace_rustfmt                                          | 87 µs and 516 ns                      | 0.00%      |
| writing_enum_crate                                         | 338 ms, 363 µs and 321 ns             | 1.78%      |
| writing_crate_toml                                         | 636 ms, 971 µs and 418 ns             | 3.35%      |
| writing_crate_lib                                          | 16 seconds, 679 ms, 177 µs and 249 ns | 87.66%     |
| writing_sink_crate_toml                                    | 365 µs and 502 ns                     | 0.00%      |
| writing_sink_crate_lib                                     | 930 ms, 543 µs and 597 ns             | 4.89%      |
| writing_sink_crate_toml_aps-dag-connetto_durable_instances | 29 µs and 596 ns                      | 0.00%      |
| writing_sink_crate_lib_aps-dag-connetto_durable_instances  | 15 ms, 739 µs and 233 ns              | 0.08%      |
| writing_sink_crate_toml_aps-dag-connetto_sync_events       | 42 µs and 180 ns                      | 0.00%      |
| writing_sink_crate_lib_aps-dag-connetto_sync_events        | 16 ms, 191 µs and 379 ns              | 0.09%      |
| writing_sink_crate_toml_aps-dag-grantees                   | 353 µs and 498 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-grantees                    | 24 ms, 727 µs and 551 ns              | 0.13%      |
| writing_sink_crate_toml_aps-dag-login_sessions             | 28 µs and 655 ns                      | 0.00%      |
| writing_sink_crate_lib_aps-dag-login_sessions              | 15 ms, 121 µs and 436 ns              | 0.08%      |
| writing_sink_crate_toml_aps-dag-resources                  | 295 µs and 289 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-resources                   | 22 ms, 111 µs and 785 ns              | 0.12%      |
| writing_sink_crate_toml_aps-dag-users                      | 87 µs and 476 ns                      | 0.00%      |
| writing_sink_crate_lib_aps-dag-users                       | 16 ms, 566 µs and 768 ns              | 0.09%      |
| writing_sink_crate_toml_aps-dag-value_declarations         | 171 µs and 23 ns                      | 0.00%      |
| writing_sink_crate_lib_aps-dag-value_declarations          | 19 ms, 128 µs and 383 ns              | 0.10%      |
| writing_sink_crate_toml_aps-dag-values                     | 145 µs and 224 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-values                      | 17 ms, 313 µs and 641 ns              | 0.09%      |
| workspace_toml                                             | 292 ms, 538 µs and 409 ns             | 1.54%      |
