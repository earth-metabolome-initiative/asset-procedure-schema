# Time Report for APS Generation

The total time spent on all tasks was 4 minutes.
The slowest task was `Schema Validation` which took 4 minutes, 19 seconds, 162 ms, 267 µs and 551 ns (91.63% of all time).

| name                               | time                                             | percentage |
|------------------------------------|--------------------------------------------------|------------|
| Database Introspection             | 5 seconds, 287 ms, 818 µs and 428 ns             | 1.87%      |
| Schema Validation                  | 4 minutes, 19 seconds, 162 ms, 267 µs and 551 ns | 91.63%     |
| SQL Workspace Generation           | 17 seconds, 525 ms, 47 µs and 924 ns             | 6.20%      |
| TOML Formatting                    | 225 ms, 875 µs and 863 ns                        | 0.08%      |
| Code Formatting (1)                | 619 ms, 228 µs and 112 ns                        | 0.22%      |
| Workspace Dependency Visualization | 14 ms, 77 µs and 347 ns                          | 0.00%      |
| DAG Structure Visualization        | 9 ms, 84 µs and 660 ns                           | 0.00%      |

## Time Report for SQL Workspace Generation

The total time spent on all tasks was 17 seconds.
The slowest task was `writing_crate_lib` which took 15 seconds, 414 ms, 867 µs and 36 ns (87.96% of all time).

| name                                                       | time                                 | percentage |
|------------------------------------------------------------|--------------------------------------|------------|
| workspace_rustfmt                                          | 45 µs and 466 ns                     | 0.00%      |
| writing_enum_crate                                         | 333 ms, 683 µs and 147 ns            | 1.90%      |
| writing_crate_toml                                         | 540 ms, 539 µs and 810 ns            | 3.08%      |
| writing_crate_lib                                          | 15 seconds, 414 ms, 867 µs and 36 ns | 87.96%     |
| writing_sink_crate_toml                                    | 433 µs and 920 ns                    | 0.00%      |
| writing_sink_crate_lib                                     | 914 ms, 269 µs and 89 ns             | 5.22%      |
| writing_sink_crate_toml_aps-dag-connetto_durable_instances | 48 µs and 672 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-connetto_durable_instances  | 14 ms, 875 µs and 485 ns             | 0.08%      |
| writing_sink_crate_toml_aps-dag-connetto_sync_events       | 27 µs and 31 ns                      | 0.00%      |
| writing_sink_crate_lib_aps-dag-connetto_sync_events        | 16 ms, 111 µs and 602 ns             | 0.09%      |
| writing_sink_crate_toml_aps-dag-grantees                   | 297 µs and 662 ns                    | 0.00%      |
| writing_sink_crate_lib_aps-dag-grantees                    | 24 ms, 713 µs and 710 ns             | 0.14%      |
| writing_sink_crate_toml_aps-dag-login_sessions             | 31 µs and 480 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-login_sessions              | 14 ms, 767 µs and 170 ns             | 0.08%      |
| writing_sink_crate_toml_aps-dag-resources                  | 279 µs and 217 ns                    | 0.00%      |
| writing_sink_crate_lib_aps-dag-resources                   | 25 ms, 582 µs and 632 ns             | 0.15%      |
| writing_sink_crate_toml_aps-dag-users                      | 90 µs and 572 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-users                       | 17 ms, 452 µs and 846 ns             | 0.10%      |
| writing_sink_crate_toml_aps-dag-value_declarations         | 120 µs and 97 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-value_declarations          | 17 ms, 881 µs and 66 ns              | 0.10%      |
| writing_sink_crate_toml_aps-dag-values                     | 81 µs and 985 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-values                      | 15 ms, 642 µs and 715 ns             | 0.09%      |
| workspace_toml                                             | 173 ms, 205 µs and 514 ns            | 0.99%      |
