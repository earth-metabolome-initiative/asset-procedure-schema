# Time Report for APS Generation

The total time spent on all tasks was 5 minutes.
The slowest task was `Schema Validation` which took 4 minutes, 27 seconds, 649 ms, 370 µs and 108 ns (79.21% of all time).

| name                               | time                                             | percentage |
|------------------------------------|--------------------------------------------------|------------|
| Database Introspection             | 48 seconds, 15 ms, 71 µs and 820 ns              | 14.21%     |
| Schema Validation                  | 4 minutes, 27 seconds, 649 ms, 370 µs and 108 ns | 79.21%     |
| SQL Workspace Generation           | 20 seconds, 996 ms, 60 µs and 489 ns             | 6.21%      |
| TOML Formatting                    | 332 ms, 808 µs and 7 ns                          | 0.10%      |
| Code Formatting (1)                | 861 ms, 911 µs and 951 ns                        | 0.26%      |
| Workspace Dependency Visualization | 13 ms, 266 µs and 93 ns                          | 0.00%      |
| DAG Structure Visualization        | 9 ms, 238 µs and 130 ns                          | 0.00%      |

## Time Report for SQL Workspace Generation

The total time spent on all tasks was 20 seconds.
The slowest task was `writing_crate_lib` which took 18 seconds, 469 ms, 447 µs and 552 ns (87.97% of all time).

| name                                                       | time                                  | percentage |
|------------------------------------------------------------|---------------------------------------|------------|
| workspace_rustfmt                                          | 46 µs and 488 ns                      | 0.00%      |
| writing_enum_crate                                         | 356 ms, 884 µs and 308 ns             | 1.70%      |
| writing_crate_toml                                         | 721 ms, 435 µs and 763 ns             | 3.44%      |
| writing_crate_lib                                          | 18 seconds, 469 ms, 447 µs and 552 ns | 87.97%     |
| writing_sink_crate_toml                                    | 424 µs and 643 ns                     | 0.00%      |
| writing_sink_crate_lib                                     | 993 ms, 108 µs and 222 ns             | 4.73%      |
| writing_sink_crate_toml_aps-dag-connetto_durable_instances | 43 µs and 933 ns                      | 0.00%      |
| writing_sink_crate_lib_aps-dag-connetto_durable_instances  | 15 ms, 261 µs and 845 ns              | 0.07%      |
| writing_sink_crate_toml_aps-dag-connetto_sync_events       | 27 µs and 431 ns                      | 0.00%      |
| writing_sink_crate_lib_aps-dag-connetto_sync_events        | 14 ms, 996 µs and 263 ns              | 0.07%      |
| writing_sink_crate_toml_aps-dag-grantees                   | 317 µs and 369 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-grantees                    | 27 ms, 249 µs and 230 ns              | 0.13%      |
| writing_sink_crate_toml_aps-dag-login_sessions             | 40 µs and 457 ns                      | 0.00%      |
| writing_sink_crate_lib_aps-dag-login_sessions              | 16 ms, 545 µs and 541 ns              | 0.08%      |
| writing_sink_crate_toml_aps-dag-resources                  | 312 µs and 851 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-resources                   | 25 ms, 612 µs and 948 ns              | 0.12%      |
| writing_sink_crate_toml_aps-dag-users                      | 157 µs and 748 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-users                       | 19 ms, 303 µs and 403 ns              | 0.09%      |
| writing_sink_crate_toml_aps-dag-value_declarations         | 178 µs and 347 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-value_declarations          | 19 ms, 990 µs and 422 ns              | 0.10%      |
| writing_sink_crate_toml_aps-dag-values                     | 145 µs and 144 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-values                      | 18 ms, 869 µs and 844 ns              | 0.09%      |
| workspace_toml                                             | 295 ms, 660 µs and 737 ns             | 1.41%      |
