# Time Report for APS Generation

The total time spent on all tasks was 6 minutes.
The slowest task was `Schema Validation` which took 6 minutes, 12 seconds, 285 ms, 804 µs and 60 ns (93.70% of all time).

| name                               | time                                            | percentage |
|------------------------------------|-------------------------------------------------|------------|
| Database Introspection             | 4 seconds, 605 ms, 291 µs and 41 ns             | 1.16%      |
| Schema Validation                  | 6 minutes, 12 seconds, 285 ms, 804 µs and 60 ns | 93.70%     |
| SQL Workspace Generation           | 19 seconds, 576 ms, 547 µs and 988 ns           | 4.93%      |
| TOML Formatting                    | 51 ms, 697 µs and 763 ns                        | 0.01%      |
| Code Formatting (1)                | 786 ms, 867 µs and 736 ns                       | 0.20%      |
| Workspace Dependency Visualization | 14 ms, 121 µs and 892 ns                        | 0.00%      |
| DAG Structure Visualization        | 9 ms, 562 µs and 935 ns                         | 0.00%      |

## Time Report for SQL Workspace Generation

The total time spent on all tasks was 19 seconds.
The slowest task was `writing_crate_lib` which took 17 seconds, 174 ms, 352 µs and 795 ns (87.73% of all time).

| name                                                       | time                                  | percentage |
|------------------------------------------------------------|---------------------------------------|------------|
| workspace_rustfmt                                          | 99 µs and 308 ns                      | 0.00%      |
| writing_enum_crate                                         | 354 ms, 22 µs and 30 ns               | 1.81%      |
| writing_crate_toml                                         | 630 ms, 663 µs and 873 ns             | 3.22%      |
| writing_crate_lib                                          | 17 seconds, 174 ms, 352 µs and 795 ns | 87.73%     |
| writing_sink_crate_toml                                    | 457 µs and 956 ns                     | 0.00%      |
| writing_sink_crate_lib                                     | 965 ms, 666 µs and 560 ns             | 4.93%      |
| writing_sink_crate_toml_aps-dag-connetto_durable_instances | 47 µs and 660 ns                      | 0.00%      |
| writing_sink_crate_lib_aps-dag-connetto_durable_instances  | 17 ms, 234 µs and 385 ns              | 0.09%      |
| writing_sink_crate_toml_aps-dag-connetto_sync_events       | 49 µs and 333 ns                      | 0.00%      |
| writing_sink_crate_lib_aps-dag-connetto_sync_events        | 18 ms, 551 µs and 193 ns              | 0.09%      |
| writing_sink_crate_toml_aps-dag-grantees                   | 320 µs and 385 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-grantees                    | 27 ms, 885 µs and 135 ns              | 0.14%      |
| writing_sink_crate_toml_aps-dag-login_sessions             | 37 µs and 641 ns                      | 0.00%      |
| writing_sink_crate_lib_aps-dag-login_sessions              | 19 ms, 168 µs and 390 ns              | 0.10%      |
| writing_sink_crate_toml_aps-dag-resources                  | 309 µs and 585 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-resources                   | 23 ms, 212 µs and 955 ns              | 0.12%      |
| writing_sink_crate_toml_aps-dag-users                      | 146 µs and 837 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-users                       | 18 ms, 31 µs and 411 ns               | 0.09%      |
| writing_sink_crate_toml_aps-dag-value_declarations         | 150 µs and 224 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-value_declarations          | 19 ms, 522 µs and 780 ns              | 0.10%      |
| writing_sink_crate_toml_aps-dag-values                     | 95 µs and 791 ns                      | 0.00%      |
| writing_sink_crate_lib_aps-dag-values                      | 17 ms, 202 µs and 163 ns              | 0.09%      |
| workspace_toml                                             | 289 ms, 319 µs and 598 ns             | 1.48%      |
