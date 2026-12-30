# Time Report for APS Generation

The total time spent on all tasks was 5 minutes.
The slowest task was `Schema Validation` which took 5 minutes, 28 seconds, 204 ms, 804 µs and 957 ns (92.76% of all time).

| name                               | time                                             | percentage |
|------------------------------------|--------------------------------------------------|------------|
| Database Introspection             | 4 seconds, 297 ms, 844 µs and 835 ns             | 1.21%      |
| Schema Validation                  | 5 minutes, 28 seconds, 204 ms, 804 µs and 957 ns | 92.76%     |
| SQL Workspace Generation           | 20 seconds, 170 ms, 343 µs and 793 ns            | 5.70%      |
| TOML Formatting                    | 395 ms, 885 µs and 812 ns                        | 0.11%      |
| Code Formatting (1)                | 712 ms, 206 µs and 224 ns                        | 0.20%      |
| Workspace Dependency Visualization | 12 ms, 906 µs and 171 ns                         | 0.00%      |
| DAG Structure Visualization        | 9 ms, 501 µs and 390 ns                          | 0.00%      |

## Time Report for SQL Workspace Generation

The total time spent on all tasks was 20 seconds.
The slowest task was `writing_crate_lib` which took 17 seconds, 689 ms, 145 µs and 468 ns (87.70% of all time).

| name                                                       | time                                  | percentage |
|------------------------------------------------------------|---------------------------------------|------------|
| workspace_rustfmt                                          | 86 µs and 82 ns                       | 0.00%      |
| writing_enum_crate                                         | 344 ms, 968 µs and 392 ns             | 1.71%      |
| writing_crate_toml                                         | 678 ms, 153 µs and 520 ns             | 3.36%      |
| writing_crate_lib                                          | 17 seconds, 689 ms, 145 µs and 468 ns | 87.70%     |
| writing_sink_crate_toml                                    | 435 µs and 132 ns                     | 0.00%      |
| writing_sink_crate_lib                                     | 985 ms, 561 µs and 9 ns               | 4.89%      |
| writing_sink_crate_toml_aps-dag-connetto_durable_instances | 46 µs and 708 ns                      | 0.00%      |
| writing_sink_crate_lib_aps-dag-connetto_durable_instances  | 16 ms, 823 µs and 582 ns              | 0.08%      |
| writing_sink_crate_toml_aps-dag-connetto_sync_events       | 38 µs and 613 ns                      | 0.00%      |
| writing_sink_crate_lib_aps-dag-connetto_sync_events        | 17 ms, 448 µs and 172 ns              | 0.09%      |
| writing_sink_crate_toml_aps-dag-grantees                   | 308 µs and 212 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-grantees                    | 27 ms, 711 µs and 400 ns              | 0.14%      |
| writing_sink_crate_toml_aps-dag-login_sessions             | 40 µs and 346 ns                      | 0.00%      |
| writing_sink_crate_lib_aps-dag-login_sessions              | 18 ms, 225 µs and 360 ns              | 0.09%      |
| writing_sink_crate_toml_aps-dag-resources                  | 321 µs and 227 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-resources                   | 26 ms, 387 µs and 48 ns               | 0.13%      |
| writing_sink_crate_toml_aps-dag-users                      | 145 µs and 605 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-users                       | 19 ms, 3 µs and 851 ns                | 0.09%      |
| writing_sink_crate_toml_aps-dag-value_declarations         | 170 µs and 883 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-value_declarations          | 20 ms, 719 µs and 813 ns              | 0.10%      |
| writing_sink_crate_toml_aps-dag-values                     | 122 µs and 842 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-values                      | 19 ms, 228 µs and 756 ns              | 0.10%      |
| workspace_toml                                             | 305 ms, 251 µs and 772 ns             | 1.51%      |
