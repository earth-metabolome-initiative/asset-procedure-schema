# Time Report for APS Generation

The total time spent on all tasks was 6 minutes.
The slowest task was `Schema Validation` which took 5 minutes, 57 seconds, 3 ms, 419 µs and 212 ns (93.47% of all time).

| name                               | time                                           | percentage |
|------------------------------------|------------------------------------------------|------------|
| Database Introspection             | 4 seconds, 865 ms, 775 µs and 511 ns           | 1.27%      |
| Schema Validation                  | 5 minutes, 57 seconds, 3 ms, 419 µs and 212 ns | 93.47%     |
| SQL Workspace Generation           | 18 seconds, 977 ms, 133 µs and 907 ns          | 4.97%      |
| TOML Formatting                    | 385 ms, 795 µs and 979 ns                      | 0.10%      |
| Code Formatting (1)                | 692 ms, 304 µs and 498 ns                      | 0.18%      |
| Workspace Dependency Visualization | 13 ms, 508 µs and 715 ns                       | 0.00%      |
| DAG Structure Visualization        | 8 ms, 660 µs and 317 ns                        | 0.00%      |

## Time Report for SQL Workspace Generation

The total time spent on all tasks was 18 seconds.
The slowest task was `writing_crate_lib` which took 16 seconds, 647 ms, 125 µs and 668 ns (87.72% of all time).

| name                                                       | time                                  | percentage |
|------------------------------------------------------------|---------------------------------------|------------|
| workspace_rustfmt                                          | 44 µs and 383 ns                      | 0.00%      |
| writing_enum_crate                                         | 343 ms, 473 µs and 867 ns             | 1.81%      |
| writing_crate_toml                                         | 628 ms, 179 µs and 69 ns              | 3.31%      |
| writing_crate_lib                                          | 16 seconds, 647 ms, 125 µs and 668 ns | 87.72%     |
| writing_sink_crate_toml                                    | 334 µs and 353 ns                     | 0.00%      |
| writing_sink_crate_lib                                     | 910 ms, 862 µs and 779 ns             | 4.80%      |
| writing_sink_crate_toml_aps-dag-connetto_durable_instances | 34 µs and 575 ns                      | 0.00%      |
| writing_sink_crate_lib_aps-dag-connetto_durable_instances  | 15 ms, 465 µs and 315 ns              | 0.08%      |
| writing_sink_crate_toml_aps-dag-connetto_sync_events       | 28 µs and 223 ns                      | 0.00%      |
| writing_sink_crate_lib_aps-dag-connetto_sync_events        | 17 ms, 469 µs and 153 ns              | 0.09%      |
| writing_sink_crate_toml_aps-dag-grantees                   | 284 µs and 247 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-grantees                    | 23 ms, 34 µs and 428 ns               | 0.12%      |
| writing_sink_crate_toml_aps-dag-login_sessions             | 39 µs and 144 ns                      | 0.00%      |
| writing_sink_crate_lib_aps-dag-login_sessions              | 17 ms, 482 µs and 489 ns              | 0.09%      |
| writing_sink_crate_toml_aps-dag-resources                  | 258 µs and 378 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-resources                   | 23 ms, 303 µs and 146 ns              | 0.12%      |
| writing_sink_crate_toml_aps-dag-users                      | 94 µs and 248 ns                      | 0.00%      |
| writing_sink_crate_lib_aps-dag-users                       | 18 ms, 419 µs and 751 ns              | 0.10%      |
| writing_sink_crate_toml_aps-dag-value_declarations         | 102 µs and 815 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-value_declarations          | 19 ms, 688 µs and 641 ns              | 0.10%      |
| writing_sink_crate_toml_aps-dag-values                     | 104 µs and 968 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-values                      | 18 ms, 926 µs and 770 ns              | 0.10%      |
| workspace_toml                                             | 292 ms, 377 µs and 497 ns             | 1.54%      |
