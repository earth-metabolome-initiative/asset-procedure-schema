# Time Report for APS Generation

The total time spent on all tasks was 29 minutes.
The slowest task was `Schema Validation` which took 25 minutes, 19 seconds, 693 ms, 679 µs and 753 ns (87.08% of all time).

| name                               | time                                              | percentage |
|------------------------------------|---------------------------------------------------|------------|
| Database Introspection             | 6 seconds, 427 ms, 109 µs and 473 ns              | 0.37%      |
| Schema Validation                  | 25 minutes, 19 seconds, 693 ms, 679 µs and 753 ns | 87.08%     |
| SQL Workspace Generation           | 2 minutes, 30 seconds, 574 ms, 366 µs and 520 ns  | 8.63%      |
| TOML Formatting                    | 170 ms, 278 µs and 3 ns                           | 0.01%      |
| Code Formatting (1)                | 795 ms, 572 µs and 526 ns                         | 0.05%      |
| Clippy Fixes                       | 1 minute, 2 seconds, 307 ms, 801 µs and 927 ns    | 3.57%      |
| Code Formatting (2)                | 514 ms, 109 µs and 869 ns                         | 0.03%      |
| Workspace Dependency Visualization | 2 seconds, 334 ms, 74 µs and 975 ns               | 0.13%      |
| DAG Structure Visualization        | 2 seconds, 382 ms, 865 µs and 63 ns               | 0.14%      |

## Time Report for SQL Workspace Generation

The total time spent on all tasks was 2 minutes.
The slowest task was `writing_crate_lib` which took 1 minute, 25 seconds, 968 ms, 370 µs and 604 ns (57.09% of all time).

| name                                           | time                                            | percentage |
|------------------------------------------------|-------------------------------------------------|------------|
| writing_enum_crate                             | 17 ms, 886 µs and 438 ns                        | 0.01%      |
| writing_crate_toml                             | 29 seconds, 850 ms, 634 µs and 691 ns           | 19.82%     |
| writing_crate_lib                              | 1 minute, 25 seconds, 968 ms, 370 µs and 604 ns | 57.09%     |
| writing_sink_crate_toml                        | 592 µs and 18 ns                                | 0.00%      |
| writing_sink_crate_lib                         | 6 seconds, 281 ms, 498 µs and 854 ns            | 4.17%      |
| writing_sink_crate_toml_aps-dag-grantees       | 634 µs and 289 ns                               | 0.00%      |
| writing_sink_crate_lib_aps-dag-grantees        | 3 ms, 2 µs and 152 ns                           | 0.00%      |
| writing_sink_crate_toml_aps-dag-login_sessions | 303 µs and 303 ns                               | 0.00%      |
| writing_sink_crate_lib_aps-dag-login_sessions  | 248 µs and 921 ns                               | 0.00%      |
| writing_sink_crate_toml_aps-dag-resources      | 403 µs and 52 ns                                | 0.00%      |
| writing_sink_crate_lib_aps-dag-resources       | 2 ms, 709 µs and 149 ns                         | 0.00%      |
| writing_sink_crate_toml_aps-dag-users          | 363 µs and 987 ns                               | 0.00%      |
| writing_sink_crate_lib_aps-dag-users           | 1 ms, 443 µs and 187 ns                         | 0.00%      |
| workspace_toml                                 | 28 seconds, 445 ms, 973 µs and 283 ns           | 18.89%     |
| workspace_rustfmt                              | 302 µs and 592 ns                               | 0.00%      |
