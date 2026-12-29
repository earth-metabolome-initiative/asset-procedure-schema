# Time Report for APS Generation

The total time spent on all tasks was 4 minutes.
The slowest task was `Schema Validation` which took 4 minutes, 2 seconds, 751 ms, 670 µs and 995 ns (89.33% of all time).

| name                               | time                                            | percentage |
|------------------------------------|-------------------------------------------------|------------|
| Database Introspection             | 3 seconds, 985 ms, 680 µs and 533 ns            | 1.47%      |
| Schema Validation                  | 4 minutes, 2 seconds, 751 ms, 670 µs and 995 ns | 89.33%     |
| SQL Workspace Generation           | 16 seconds, 359 ms, 270 µs and 424 ns           | 6.02%      |
| TOML Formatting                    | 238 ms, 659 µs and 64 ns                        | 0.09%      |
| Code Formatting (1)                | 689 ms, 784 µs and 724 ns                       | 0.25%      |
| Clippy Fixes                       | 7 seconds, 21 ms, 567 µs and 217 ns             | 2.58%      |
| Code Formatting (2)                | 685 ms, 791 µs and 539 ns                       | 0.25%      |
| Workspace Dependency Visualization | 12 ms, 475 µs and 744 ns                        | 0.00%      |
| DAG Structure Visualization        | 8 ms, 681 µs and 471 ns                         | 0.00%      |

## Time Report for SQL Workspace Generation

The total time spent on all tasks was 16 seconds.
The slowest task was `writing_crate_lib` which took 14 seconds, 377 ms, 33 µs and 230 ns (87.88% of all time).

| name                                                       | time                                 | percentage |
|------------------------------------------------------------|--------------------------------------|------------|
| workspace_rustfmt                                          | 38 µs and 943 ns                     | 0.00%      |
| writing_enum_crate                                         | 329 ms, 103 µs and 989 ns            | 2.01%      |
| writing_crate_toml                                         | 454 ms, 629 µs and 880 ns            | 2.78%      |
| writing_crate_lib                                          | 14 seconds, 377 ms, 33 µs and 230 ns | 87.88%     |
| writing_sink_crate_toml                                    | 373 µs and 456 ns                    | 0.00%      |
| writing_sink_crate_lib                                     | 877 ms, 387 µs and 553 ns            | 5.36%      |
| writing_sink_crate_toml_aps-dag-connetto_durable_instances | 41 µs and 67 ns                      | 0.00%      |
| writing_sink_crate_lib_aps-dag-connetto_durable_instances  | 15 ms, 110 µs and 288 ns             | 0.09%      |
| writing_sink_crate_toml_aps-dag-connetto_sync_events       | 27 µs and 603 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-connetto_sync_events        | 15 ms, 107 µs and 443 ns             | 0.09%      |
| writing_sink_crate_toml_aps-dag-grantees                   | 236 µs and 697 ns                    | 0.00%      |
| writing_sink_crate_lib_aps-dag-grantees                    | 22 ms, 920 µs and 915 ns             | 0.14%      |
| writing_sink_crate_toml_aps-dag-login_sessions             | 28 µs and 914 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-login_sessions              | 14 ms, 507 µs and 180 ns             | 0.09%      |
| writing_sink_crate_toml_aps-dag-resources                  | 212 µs and 831 ns                    | 0.00%      |
| writing_sink_crate_lib_aps-dag-resources                   | 22 ms, 907 µs and 659 ns             | 0.14%      |
| writing_sink_crate_toml_aps-dag-users                      | 74 µs and 731 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-users                       | 18 ms, 186 µs and 786 ns             | 0.11%      |
| writing_sink_crate_toml_aps-dag-value_declarations         | 79 µs and 410 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-value_declarations          | 17 ms, 487 µs and 556 ns             | 0.11%      |
| writing_sink_crate_toml_aps-dag-values                     | 75 µs and 92 ns                      | 0.00%      |
| writing_sink_crate_lib_aps-dag-values                      | 17 ms, 32 µs and 657 ns              | 0.10%      |
| workspace_toml                                             | 176 ms, 666 µs and 544 ns            | 1.08%      |
