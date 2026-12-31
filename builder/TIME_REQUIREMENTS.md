# Time Report for APS Generation

The total time spent on all tasks was 6 minutes.
The slowest task was `Schema Validation` which took 5 minutes, 35 seconds, 837 ms, 207 µs and 436 ns (93.13% of all time).

| name                               | time                                             | percentage |
|------------------------------------|--------------------------------------------------|------------|
| Database Introspection             | 4 seconds, 397 ms, 472 µs and 619 ns             | 1.22%      |
| Schema Validation                  | 5 minutes, 35 seconds, 837 ms, 207 µs and 436 ns | 93.13%     |
| SQL Workspace Generation           | 19 seconds, 195 ms, 680 µs and 977 ns            | 5.32%      |
| TOML Formatting                    | 419 ms, 521 µs and 773 ns                        | 0.12%      |
| Code Formatting (1)                | 725 ms, 114 µs and 902 ns                        | 0.20%      |
| Workspace Dependency Visualization | 14 ms, 857 µs and 552 ns                         | 0.00%      |
| DAG Structure Visualization        | 9 ms, 131 µs and 422 ns                          | 0.00%      |

## Time Report for SQL Workspace Generation

The total time spent on all tasks was 19 seconds.
The slowest task was `writing_crate_lib` which took 16 seconds, 820 ms, 324 µs and 220 ns (87.63% of all time).

| name                                                       | time                                  | percentage |
|------------------------------------------------------------|---------------------------------------|------------|
| workspace_rustfmt                                          | 65 µs and 233 ns                      | 0.00%      |
| writing_enum_crate                                         | 337 ms, 536 µs and 874 ns             | 1.76%      |
| writing_crate_toml                                         | 640 ms, 751 µs and 758 ns             | 3.34%      |
| writing_crate_lib                                          | 16 seconds, 820 ms, 324 µs and 220 ns | 87.63%     |
| writing_sink_crate_toml                                    | 388 µs and 134 ns                     | 0.00%      |
| writing_sink_crate_lib                                     | 937 ms, 928 µs and 746 ns             | 4.89%      |
| writing_sink_crate_toml_aps-dag-connetto_durable_instances | 43 µs and 793 ns                      | 0.00%      |
| writing_sink_crate_lib_aps-dag-connetto_durable_instances  | 15 ms, 618 µs and 863 ns              | 0.08%      |
| writing_sink_crate_toml_aps-dag-connetto_sync_events       | 41 µs and 208 ns                      | 0.00%      |
| writing_sink_crate_lib_aps-dag-connetto_sync_events        | 15 ms, 765 µs and 389 ns              | 0.08%      |
| writing_sink_crate_toml_aps-dag-grantees                   | 332 µs and 419 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-grantees                    | 23 ms, 901 µs and 820 ns              | 0.12%      |
| writing_sink_crate_toml_aps-dag-login_sessions             | 38 µs and 373 ns                      | 0.00%      |
| writing_sink_crate_lib_aps-dag-login_sessions              | 15 ms, 933 µs and 739 ns              | 0.08%      |
| writing_sink_crate_toml_aps-dag-resources                  | 311 µs and 108 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-resources                   | 24 ms, 381 µs and 918 ns              | 0.13%      |
| writing_sink_crate_toml_aps-dag-users                      | 127 µs and 100 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-users                       | 18 ms, 268 µs and 925 ns              | 0.10%      |
| writing_sink_crate_toml_aps-dag-value_declarations         | 171 µs and 925 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-value_declarations          | 20 ms, 468 µs and 586 ns              | 0.11%      |
| writing_sink_crate_toml_aps-dag-values                     | 109 µs and 798 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-values                      | 19 ms, 909 µs and 999 ns              | 0.10%      |
| workspace_toml                                             | 303 ms, 261 µs and 49 ns              | 1.58%      |
