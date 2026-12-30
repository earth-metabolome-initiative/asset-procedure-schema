# Time Report for APS Generation

The total time spent on all tasks was 6 minutes.
The slowest task was `Schema Validation` which took 6 minutes, 11 seconds, 579 ms, 568 µs and 19 ns (93.79% of all time).

| name                               | time                                            | percentage |
|------------------------------------|-------------------------------------------------|------------|
| Database Introspection             | 6 seconds, 155 ms, 390 µs and 264 ns            | 1.55%      |
| Schema Validation                  | 6 minutes, 11 seconds, 579 ms, 568 µs and 19 ns | 93.79%     |
| SQL Workspace Generation           | 17 seconds, 675 ms, 988 µs and 779 ns           | 4.46%      |
| TOML Formatting                    | 48 ms, 95 µs and 809 ns                         | 0.01%      |
| Code Formatting (1)                | 716 ms, 38 µs and 570 ns                        | 0.18%      |
| Workspace Dependency Visualization | 11 ms, 960 µs and 645 ns                        | 0.00%      |
| DAG Structure Visualization        | 8 ms, 489 µs and 469 ns                         | 0.00%      |

## Time Report for SQL Workspace Generation

The total time spent on all tasks was 17 seconds.
The slowest task was `writing_crate_lib` which took 15 seconds, 445 ms, 474 µs and 425 ns (87.38% of all time).

| name                                                       | time                                  | percentage |
|------------------------------------------------------------|---------------------------------------|------------|
| workspace_rustfmt                                          | 63 µs and 510 ns                      | 0.00%      |
| writing_enum_crate                                         | 348 ms, 644 µs and 263 ns             | 1.97%      |
| writing_crate_toml                                         | 507 ms, 47 µs and 878 ns              | 2.87%      |
| writing_crate_lib                                          | 15 seconds, 445 ms, 474 µs and 425 ns | 87.38%     |
| writing_sink_crate_toml                                    | 346 µs and 165 ns                     | 0.00%      |
| writing_sink_crate_lib                                     | 972 ms, 972 µs and 951 ns             | 5.50%      |
| writing_sink_crate_toml_aps-dag-connetto_durable_instances | 59 µs and 793 ns                      | 0.00%      |
| writing_sink_crate_lib_aps-dag-connetto_durable_instances  | 19 ms, 803 µs and 300 ns              | 0.11%      |
| writing_sink_crate_toml_aps-dag-connetto_sync_events       | 50 µs and 315 ns                      | 0.00%      |
| writing_sink_crate_lib_aps-dag-connetto_sync_events        | 17 ms, 687 µs and 558 ns              | 0.10%      |
| writing_sink_crate_toml_aps-dag-grantees                   | 305 µs and 408 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-grantees                    | 31 ms, 913 µs and 848 ns              | 0.18%      |
| writing_sink_crate_toml_aps-dag-login_sessions             | 43 µs and 993 ns                      | 0.00%      |
| writing_sink_crate_lib_aps-dag-login_sessions              | 18 ms, 463 µs and 155 ns              | 0.10%      |
| writing_sink_crate_toml_aps-dag-resources                  | 385 µs and 338 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-resources                   | 30 ms, 328 µs and 510 ns              | 0.17%      |
| writing_sink_crate_toml_aps-dag-users                      | 115 µs and 178 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-users                       | 20 ms, 480 µs and 291 ns              | 0.12%      |
| writing_sink_crate_toml_aps-dag-value_declarations         | 119 µs and 195 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-value_declarations          | 21 ms, 152 µs and 131 ns              | 0.12%      |
| writing_sink_crate_toml_aps-dag-values                     | 126 µs and 329 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-values                      | 18 ms, 557 µs and 885 ns              | 0.10%      |
| workspace_toml                                             | 221 ms, 847 µs and 360 ns             | 1.26%      |
