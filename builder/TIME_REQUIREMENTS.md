# Time Report for APS Generation

The total time spent on all tasks was 6 minutes.
The slowest task was `Schema Validation` which took 6 minutes, 13 seconds, 99 ms, 137 µs and 553 ns (92.96% of all time).

| name                               | time                                            | percentage |
|------------------------------------|-------------------------------------------------|------------|
| Database Introspection             | 4 seconds, 966 ms, 266 µs and 476 ns            | 1.24%      |
| Schema Validation                  | 6 minutes, 13 seconds, 99 ms, 137 µs and 553 ns | 92.96%     |
| SQL Workspace Generation           | 22 seconds, 237 ms, 698 µs and 489 ns           | 5.54%      |
| TOML Formatting                    | 201 ms, 218 µs and 790 ns                       | 0.05%      |
| Code Formatting (1)                | 832 ms, 936 µs and 344 ns                       | 0.21%      |
| Workspace Dependency Visualization | 14 ms, 349 µs and 180 ns                        | 0.00%      |
| DAG Structure Visualization        | 10 ms, 269 µs and 155 ns                        | 0.00%      |

## Time Report for SQL Workspace Generation

The total time spent on all tasks was 22 seconds.
The slowest task was `writing_crate_lib` which took 19 seconds, 512 ms, 340 µs and 285 ns (87.74% of all time).

| name                                                       | time                                  | percentage |
|------------------------------------------------------------|---------------------------------------|------------|
| workspace_rustfmt                                          | 112 µs and 282 ns                     | 0.00%      |
| writing_enum_crate                                         | 437 ms, 969 µs and 947 ns             | 1.97%      |
| writing_crate_toml                                         | 747 ms, 208 µs and 845 ns             | 3.36%      |
| writing_crate_lib                                          | 19 seconds, 512 ms, 340 µs and 285 ns | 87.74%     |
| writing_sink_crate_toml                                    | 1 ms, 688 µs and 723 ns               | 0.01%      |
| writing_sink_crate_lib                                     | 1 second, 35 ms, 201 µs and 161 ns    | 4.66%      |
| writing_sink_crate_toml_aps-dag-connetto_durable_instances | 46 µs and 137 ns                      | 0.00%      |
| writing_sink_crate_lib_aps-dag-connetto_durable_instances  | 18 ms, 657 µs and 876 ns              | 0.08%      |
| writing_sink_crate_toml_aps-dag-connetto_sync_events       | 42 µs and 811 ns                      | 0.00%      |
| writing_sink_crate_lib_aps-dag-connetto_sync_events        | 18 ms, 374 µs and 390 ns              | 0.08%      |
| writing_sink_crate_toml_aps-dag-grantees                   | 1 ms, 570 µs and 339 ns               | 0.01%      |
| writing_sink_crate_lib_aps-dag-grantees                    | 41 ms, 364 µs and 457 ns              | 0.19%      |
| writing_sink_crate_toml_aps-dag-login_sessions             | 48 µs and 932 ns                      | 0.00%      |
| writing_sink_crate_lib_aps-dag-login_sessions              | 21 ms, 256 µs and 399 ns              | 0.10%      |
| writing_sink_crate_toml_aps-dag-resources                  | 1 ms, 31 µs and 981 ns                | 0.00%      |
| writing_sink_crate_lib_aps-dag-resources                   | 27 ms, 375 µs and 578 ns              | 0.12%      |
| writing_sink_crate_toml_aps-dag-users                      | 129 µs and 635 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-users                       | 20 ms, 337 µs and 301 ns              | 0.09%      |
| writing_sink_crate_toml_aps-dag-value_declarations         | 469 µs and 839 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-value_declarations          | 21 ms, 792 µs and 242 ns              | 0.10%      |
| writing_sink_crate_toml_aps-dag-values                     | 381 µs and 612 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-values                      | 19 ms, 742 µs and 117 ns              | 0.09%      |
| workspace_toml                                             | 310 ms, 555 µs and 600 ns             | 1.40%      |
