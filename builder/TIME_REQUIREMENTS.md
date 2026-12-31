# Time Report for APS Generation

The total time spent on all tasks was 6 minutes.
The slowest task was `Schema Validation` which took 6 minutes, 2 seconds, 659 ms, 681 µs and 64 ns (91.87% of all time).

| name                               | time                                           | percentage |
|------------------------------------|------------------------------------------------|------------|
| Database Introspection             | 4 seconds, 560 ms, 782 µs and 661 ns           | 1.16%      |
| Schema Validation                  | 6 minutes, 2 seconds, 659 ms, 681 µs and 64 ns | 91.87%     |
| SQL Workspace Generation           | 26 seconds, 320 ms, 38 µs and 9 ns             | 6.67%      |
| TOML Formatting                    | 465 ms, 273 µs and 750 ns                      | 0.12%      |
| Code Formatting (1)                | 740 ms, 161 µs and 325 ns                      | 0.19%      |
| Workspace Dependency Visualization | 12 ms, 826 µs and 182 ns                       | 0.00%      |
| DAG Structure Visualization        | 9 ms, 391 µs and 155 ns                        | 0.00%      |

## Time Report for SQL Workspace Generation

The total time spent on all tasks was 26 seconds.
The slowest task was `writing_crate_lib` which took 23 seconds, 655 ms, 46 µs and 55 ns (89.87% of all time).

| name                                                       | time                                | percentage |
|------------------------------------------------------------|-------------------------------------|------------|
| workspace_rustfmt                                          | 101 µs and 762 ns                   | 0.00%      |
| writing_enum_crate                                         | 360 ms, 192 µs and 920 ns           | 1.37%      |
| writing_crate_toml                                         | 876 ms, 990 µs and 174 ns           | 3.33%      |
| writing_crate_lib                                          | 23 seconds, 655 ms, 46 µs and 55 ns | 89.87%     |
| writing_sink_crate_toml                                    | 404 µs and 194 ns                   | 0.00%      |
| writing_sink_crate_lib                                     | 959 ms, 970 µs and 278 ns           | 3.65%      |
| writing_sink_crate_toml_aps-dag-connetto_durable_instances | 37 µs and 201 ns                    | 0.00%      |
| writing_sink_crate_lib_aps-dag-connetto_durable_instances  | 15 ms, 973 µs and 104 ns            | 0.06%      |
| writing_sink_crate_toml_aps-dag-connetto_sync_events       | 36 µs and 810 ns                    | 0.00%      |
| writing_sink_crate_lib_aps-dag-connetto_sync_events        | 14 ms, 481 µs and 678 ns            | 0.06%      |
| writing_sink_crate_toml_aps-dag-grantees                   | 326 µs and 226 ns                   | 0.00%      |
| writing_sink_crate_lib_aps-dag-grantees                    | 25 ms, 494 µs and 164 ns            | 0.10%      |
| writing_sink_crate_toml_aps-dag-login_sessions             | 38 µs and 773 ns                    | 0.00%      |
| writing_sink_crate_lib_aps-dag-login_sessions              | 17 ms, 527 µs and 870 ns            | 0.07%      |
| writing_sink_crate_toml_aps-dag-resources                  | 304 µs and 435 ns                   | 0.00%      |
| writing_sink_crate_lib_aps-dag-resources                   | 23 ms, 754 µs and 780 ns            | 0.09%      |
| writing_sink_crate_toml_aps-dag-users                      | 119 µs and 245 ns                   | 0.00%      |
| writing_sink_crate_lib_aps-dag-users                       | 18 ms, 995 µs and 732 ns            | 0.07%      |
| writing_sink_crate_toml_aps-dag-value_declarations         | 164 µs and 211 ns                   | 0.00%      |
| writing_sink_crate_lib_aps-dag-value_declarations          | 19 ms, 215 µs and 397 ns            | 0.07%      |
| writing_sink_crate_toml_aps-dag-values                     | 137 µs and 119 ns                   | 0.00%      |
| writing_sink_crate_lib_aps-dag-values                      | 17 ms, 74 µs and 614 ns             | 0.06%      |
| workspace_toml                                             | 313 ms, 651 µs and 267 ns           | 1.19%      |
