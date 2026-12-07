# Time Report for APS Generation

The total time spent on all tasks was 18 minutes.
The slowest task was `Schema Validation` which took 14 minutes, 30 seconds, 974 ms, 743 µs and 728 ns (80.61% of all time).

| name                               | time                                              | percentage |
|------------------------------------|---------------------------------------------------|------------|
| Database Introspection             | 4 seconds, 430 ms, 212 µs and 578 ns              | 0.41%      |
| Schema Validation                  | 14 minutes, 30 seconds, 974 ms, 743 µs and 728 ns | 80.61%     |
| SQL Workspace Generation           | 2 minutes, 2 seconds, 543 ms, 229 µs and 326 ns   | 11.34%     |
| TOML Formatting                    | 55 ms, 528 µs and 89 ns                           | 0.01%      |
| Code Formatting (1)                | 890 ms, 912 µs and 156 ns                         | 0.08%      |
| Clippy Fixes                       | 1 minute, 16 seconds, 940 ms, 33 µs and 478 ns    | 7.12%      |
| Code Formatting (2)                | 501 ms, 498 µs and 700 ns                         | 0.05%      |
| Workspace Dependency Visualization | 2 seconds, 59 ms, 477 µs and 209 ns               | 0.19%      |
| DAG Structure Visualization        | 2 seconds, 57 ms, 549 µs and 19 ns                | 0.19%      |

## Time Report for SQL Workspace Generation

The total time spent on all tasks was 2 minutes.
The slowest task was `writing_crate_lib` which took 1 minute, 6 seconds, 494 ms, 153 µs and 984 ns (54.26% of all time).

| name                                           | time                                           | percentage |
|------------------------------------------------|------------------------------------------------|------------|
| writing_enum_crate                             | 12 ms, 973 µs and 118 ns                       | 0.01%      |
| writing_crate_toml                             | 25 seconds, 452 ms, 806 µs and 645 ns          | 20.77%     |
| writing_crate_lib                              | 1 minute, 6 seconds, 494 ms, 153 µs and 984 ns | 54.26%     |
| writing_sink_crate_toml                        | 593 µs and 141 ns                              | 0.00%      |
| writing_sink_crate_lib                         | 5 seconds, 720 ms, 516 µs and 163 ns           | 4.67%      |
| writing_sink_crate_toml_aps-dag-grantees       | 611 µs and 275 ns                              | 0.00%      |
| writing_sink_crate_lib_aps-dag-grantees        | 2 ms, 841 µs and 718 ns                        | 0.00%      |
| writing_sink_crate_toml_aps-dag-login_sessions | 220 µs and 276 ns                              | 0.00%      |
| writing_sink_crate_lib_aps-dag-login_sessions  | 211 µs and 750 ns                              | 0.00%      |
| writing_sink_crate_toml_aps-dag-resources      | 365 µs and 160 ns                              | 0.00%      |
| writing_sink_crate_lib_aps-dag-resources       | 2 ms, 407 µs and 448 ns                        | 0.00%      |
| writing_sink_crate_toml_aps-dag-users          | 271 µs and 583 ns                              | 0.00%      |
| writing_sink_crate_lib_aps-dag-users           | 1 ms, 246 µs and 585 ns                        | 0.00%      |
| workspace_toml                                 | 24 seconds, 853 ms, 670 µs and 468 ns          | 20.28%     |
| workspace_rustfmt                              | 340 µs and 12 ns                               | 0.00%      |
