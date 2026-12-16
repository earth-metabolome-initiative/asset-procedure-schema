# Time Report for APS Generation

The total time spent on all tasks was 20 minutes.
The slowest task was `Schema Validation` which took 17 minutes, 57 seconds, 118 ms, 620 µs and 881 ns (88.66% of all time).

| name                               | time                                              | percentage |
|------------------------------------|---------------------------------------------------|------------|
| Database Introspection             | 1 second, 106 ms, 288 µs and 127 ns               | 0.09%      |
| Schema Validation                  | 17 minutes, 57 seconds, 118 ms, 620 µs and 881 ns | 88.66%     |
| SQL Workspace Generation           | 1 minute, 10 seconds, 508 ms, 406 µs and 608 ns   | 5.80%      |
| TOML Formatting                    | 505 ms, 232 µs and 237 ns                         | 0.04%      |
| Code Formatting (1)                | 862 ms, 569 µs and 478 ns                         | 0.07%      |
| Clippy Fixes                       | 1 minute, 716 ms, 838 µs and 728 ns               | 5.00%      |
| Code Formatting (2)                | 658 ms, 405 µs and 170 ns                         | 0.05%      |
| Workspace Dependency Visualization | 1 second, 681 ms, 35 µs and 708 ns                | 0.14%      |
| DAG Structure Visualization        | 1 second, 715 ms, 779 µs and 198 ns               | 0.14%      |

## Time Report for SQL Workspace Generation

The total time spent on all tasks was a minute.
The slowest task was `writing_crate_lib` which took 38 seconds, 756 ms, 974 µs and 259 ns (54.97% of all time).

| name                                               | time                                  | percentage |
|----------------------------------------------------|---------------------------------------|------------|
| writing_enum_crate                                 | 22 ms, 680 µs and 144 ns              | 0.03%      |
| writing_crate_toml                                 | 14 seconds, 297 ms, 22 µs and 760 ns  | 20.28%     |
| writing_crate_lib                                  | 38 seconds, 756 ms, 974 µs and 259 ns | 54.97%     |
| writing_sink_crate_toml                            | 750 µs and 77 ns                      | 0.00%      |
| writing_sink_crate_lib                             | 3 seconds, 573 ms, 652 µs and 990 ns  | 5.07%      |
| writing_sink_crate_toml_aps-dag-grantees           | 571 µs and 230 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-grantees            | 3 ms, 90 µs and 390 ns                | 0.00%      |
| writing_sink_crate_toml_aps-dag-login_sessions     | 273 µs and 306 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-login_sessions      | 281 µs and 953 ns                     | 0.00%      |
| writing_sink_crate_toml_aps-dag-resources          | 410 µs and 787 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-resources           | 2 ms, 744 µs and 246 ns               | 0.00%      |
| writing_sink_crate_toml_aps-dag-users              | 314 µs and 965 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-users               | 1 ms, 305 µs and 777 ns               | 0.00%      |
| writing_sink_crate_toml_aps-dag-value_declarations | 361 µs and 783 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-value_declarations  | 1 ms, 340 µs and 783 ns               | 0.00%      |
| workspace_toml                                     | 13 seconds, 846 ms, 304 µs and 791 ns | 19.64%     |
| workspace_rustfmt                                  | 326 µs and 367 ns                     | 0.00%      |
