# Time Report for APS Generation

The total time spent on all tasks was 21 minutes.
The slowest task was `Schema Validation` which took 19 minutes, 53 seconds, 117 ms, 984 µs and 443 ns (90.98% of all time).

| name                               | time                                              | percentage |
|------------------------------------|---------------------------------------------------|------------|
| Database Introspection             | 3 seconds, 664 ms, 783 µs and 411 ns              | 0.28%      |
| Schema Validation                  | 19 minutes, 53 seconds, 117 ms, 984 µs and 443 ns | 90.98%     |
| SQL Workspace Generation           | 1 minute, 14 seconds, 516 ms, 192 µs and 915 ns   | 5.68%      |
| TOML Formatting                    | 511 ms, 534 µs and 413 ns                         | 0.04%      |
| Code Formatting (1)                | 814 ms, 933 µs and 886 ns                         | 0.06%      |
| Clippy Fixes                       | 36 seconds, 479 ms, 480 µs and 143 ns             | 2.78%      |
| Code Formatting (2)                | 473 ms, 311 µs and 221 ns                         | 0.04%      |
| Workspace Dependency Visualization | 932 ms, 515 µs and 878 ns                         | 0.07%      |
| DAG Structure Visualization        | 931 ms, 732 µs and 587 ns                         | 0.07%      |

## Time Report for SQL Workspace Generation

The total time spent on all tasks was a minute.
The slowest task was `writing_crate_lib` which took 41 seconds, 233 ms, 723 µs and 955 ns (55.34% of all time).

| name                                      | time                                  | percentage |
|-------------------------------------------|---------------------------------------|------------|
| writing_enum_crate                        | 4 ms, 122 µs and 501 ns               | 0.01%      |
| writing_crate_toml                        | 15 seconds, 642 ms, 641 µs and 361 ns | 20.99%     |
| writing_crate_lib                         | 41 seconds, 233 ms, 723 µs and 955 ns | 55.34%     |
| writing_sink_crate_toml                   | 380 µs and 98 ns                      | 0.00%      |
| writing_sink_crate_lib                    | 3 seconds, 867 ms, 500 µs and 240 ns  | 5.19%      |
| writing_sink_crate_toml_aps-dag-grantees  | 399 µs and 565 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-grantees   | 1 ms, 572 µs and 652 ns               | 0.00%      |
| writing_sink_crate_toml_aps-dag-resources | 275 µs and 591 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-resources  | 1 ms, 300 µs and 578 ns               | 0.00%      |
| writing_sink_crate_toml_aps-dag-users     | 276 µs and 62 ns                      | 0.00%      |
| writing_sink_crate_lib_aps-dag-users      | 1 ms, 293 µs and 303 ns               | 0.00%      |
| workspace_toml                            | 13 seconds, 762 ms, 465 µs and 453 ns | 18.47%     |
| workspace_rustfmt                         | 241 µs and 556 ns                     | 0.00%      |
