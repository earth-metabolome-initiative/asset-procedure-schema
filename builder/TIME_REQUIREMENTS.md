# Time Report for APS Generation

The total time spent on all tasks was 33 minutes.
The slowest task was `Schema Validation` which took 25 minutes, 16 seconds, 563 ms, 993 µs and 493 ns (75.85% of all time).

| name                               | time                                              | percentage |
|------------------------------------|---------------------------------------------------|------------|
| Database Introspection             | 5 seconds, 684 ms, 319 µs and 487 ns              | 0.28%      |
| Schema Validation                  | 25 minutes, 16 seconds, 563 ms, 993 µs and 493 ns | 75.85%     |
| SQL Workspace Generation           | 2 minutes, 35 seconds, 612 ms, 857 µs and 85 ns   | 7.78%      |
| TOML Formatting                    | 271 ms, 843 µs and 699 ns                         | 0.01%      |
| Code Formatting (1)                | 809 ms, 772 µs and 211 ns                         | 0.04%      |
| Clippy Fixes                       | 5 minutes, 14 seconds, 387 ms, 484 µs and 170 ns  | 15.72%     |
| Code Formatting (2)                | 538 ms, 612 µs and 300 ns                         | 0.03%      |
| Workspace Dependency Visualization | 2 seconds, 741 ms, 506 µs and 342 ns              | 0.14%      |
| DAG Structure Visualization        | 2 seconds, 702 ms, 746 µs and 767 ns              | 0.14%      |

## Time Report for SQL Workspace Generation

The total time spent on all tasks was 2 minutes.
The slowest task was `writing_crate_lib` which took 1 minute, 26 seconds, 374 ms, 247 µs and 950 ns (55.51% of all time).

| name                                           | time                                            | percentage |
|------------------------------------------------|-------------------------------------------------|------------|
| writing_enum_crate                             | 23 ms, 279 µs and 568 ns                        | 0.01%      |
| writing_crate_toml                             | 32 seconds, 425 ms, 722 µs and 403 ns           | 20.84%     |
| writing_crate_lib                              | 1 minute, 26 seconds, 374 ms, 247 µs and 950 ns | 55.51%     |
| writing_sink_crate_toml                        | 966 µs and 327 ns                               | 0.00%      |
| writing_sink_crate_lib                         | 6 seconds, 489 ms, 562 µs and 892 ns            | 4.17%      |
| writing_sink_crate_toml_aps-dag-grantees       | 626 µs and 865 ns                               | 0.00%      |
| writing_sink_crate_lib_aps-dag-grantees        | 2 ms, 946 µs and 861 ns                         | 0.00%      |
| writing_sink_crate_toml_aps-dag-login_sessions | 290 µs and 930 ns                               | 0.00%      |
| writing_sink_crate_lib_aps-dag-login_sessions  | 252 µs and 738 ns                               | 0.00%      |
| writing_sink_crate_toml_aps-dag-resources      | 425 µs and 203 ns                               | 0.00%      |
| writing_sink_crate_lib_aps-dag-resources       | 2 ms, 708 µs and 619 ns                         | 0.00%      |
| writing_sink_crate_toml_aps-dag-users          | 344 µs and 671 ns                               | 0.00%      |
| writing_sink_crate_lib_aps-dag-users           | 1 ms, 450 µs and 932 ns                         | 0.00%      |
| workspace_toml                                 | 30 seconds, 289 ms, 681 µs and 875 ns           | 19.46%     |
| workspace_rustfmt                              | 349 µs and 251 ns                               | 0.00%      |
