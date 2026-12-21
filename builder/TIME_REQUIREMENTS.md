# Time Report for APS Generation

The total time spent on all tasks was 15 minutes.
The slowest task was `Schema Validation` which took 14 minutes, 3 seconds, 326 ms, 742 µs and 276 ns (88.98% of all time).

| name                               | time                                             | percentage |
|------------------------------------|--------------------------------------------------|------------|
| Database Introspection             | 1 second, 101 ms, 88 µs and 865 ns               | 0.12%      |
| Schema Validation                  | 14 minutes, 3 seconds, 326 ms, 742 µs and 276 ns | 88.98%     |
| SQL Workspace Generation           | 53 seconds, 140 ms, 833 µs and 16 ns             | 5.61%      |
| TOML Formatting                    | 278 ms, 584 µs and 738 ns                        | 0.03%      |
| Code Formatting (1)                | 741 ms, 762 µs and 353 ns                        | 0.08%      |
| Clippy Fixes                       | 47 seconds, 312 ms, 243 µs and 962 ns            | 4.99%      |
| Code Formatting (2)                | 495 ms, 345 µs and 175 ns                        | 0.05%      |
| Workspace Dependency Visualization | 683 ms, 42 µs and 80 ns                          | 0.07%      |
| DAG Structure Visualization        | 694 ms, 988 µs and 868 ns                        | 0.07%      |

## Time Report for SQL Workspace Generation

The total time spent on all tasks was a minute.
The slowest task was `writing_crate_lib` which took 30 seconds, 691 ms, 278 µs and 733 ns (57.75% of all time).

| name                                           | time                                  | percentage |
|------------------------------------------------|---------------------------------------|------------|
| writing_enum_crate                             | 16 ms, 366 µs and 207 ns              | 0.03%      |
| writing_crate_toml                             | 9 seconds, 596 ms, 157 µs and 243 ns  | 18.06%     |
| writing_crate_lib                              | 30 seconds, 691 ms, 278 µs and 733 ns | 57.75%     |
| writing_sink_crate_toml                        | 719 µs and 309 ns                     | 0.00%      |
| writing_sink_crate_lib                         | 3 seconds, 370 ms, 342 µs and 469 ns  | 6.34%      |
| writing_sink_crate_toml_aps-dag-grantees       | 635 µs and 331 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-grantees        | 3 ms, 278 µs and 316 ns               | 0.01%      |
| writing_sink_crate_toml_aps-dag-login_sessions | 380 µs and 8 ns                       | 0.00%      |
| writing_sink_crate_lib_aps-dag-login_sessions  | 302 µs and 833 ns                     | 0.00%      |
| writing_sink_crate_toml_aps-dag-resources      | 413 µs and 912 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-resources       | 3 ms, 1 µs and 763 ns                 | 0.01%      |
| writing_sink_crate_toml_aps-dag-users          | 464 µs and 57 ns                      | 0.00%      |
| writing_sink_crate_lib_aps-dag-users           | 1 ms, 644 µs and 67 ns                | 0.00%      |
| workspace_toml                                 | 9 seconds, 455 ms, 530 µs and 447 ns  | 17.79%     |
| workspace_rustfmt                              | 318 µs and 321 ns                     | 0.00%      |
