# Time Report for APS Generation

The total time spent on all tasks was 22 minutes.
The slowest task was `Schema Validation` which took 20 minutes, 2 seconds, 526 ms, 514 µs and 517 ns (89.48% of all time).

| name                               | time                                             | percentage |
|------------------------------------|--------------------------------------------------|------------|
| Database Introspection             | 1 second, 118 ms, 352 µs and 44 ns               | 0.08%      |
| Schema Validation                  | 20 minutes, 2 seconds, 526 ms, 514 µs and 517 ns | 89.48%     |
| SQL Workspace Generation           | 1 minute, 16 seconds, 601 ms, 803 µs and 716 ns  | 5.70%      |
| TOML Formatting                    | 515 ms, 947 µs and 430 ns                        | 0.04%      |
| Code Formatting (1)                | 970 ms, 486 µs and 874 ns                        | 0.07%      |
| Clippy Fixes                       | 58 seconds, 229 ms, 143 µs and 694 ns            | 4.33%      |
| Code Formatting (2)                | 570 ms, 891 µs and 858 ns                        | 0.04%      |
| Workspace Dependency Visualization | 1 second, 682 ms, 569 µs and 963 ns              | 0.13%      |
| DAG Structure Visualization        | 1 second, 695 ms, 100 µs and 468 ns              | 0.13%      |

## Time Report for SQL Workspace Generation

The total time spent on all tasks was a minute.
The slowest task was `writing_crate_lib` which took 41 seconds, 91 ms, 553 µs and 774 ns (53.64% of all time).

| name                                               | time                                  | percentage |
|----------------------------------------------------|---------------------------------------|------------|
| writing_enum_crate                                 | 25 ms, 282 µs and 376 ns              | 0.03%      |
| writing_crate_toml                                 | 15 seconds, 777 ms, 548 µs and 611 ns | 20.60%     |
| writing_crate_lib                                  | 41 seconds, 91 ms, 553 µs and 774 ns  | 53.64%     |
| writing_sink_crate_toml                            | 722 µs and 996 ns                     | 0.00%      |
| writing_sink_crate_lib                             | 3 seconds, 671 ms, 792 µs and 144 ns  | 4.79%      |
| writing_sink_crate_toml_aps-dag-grantees           | 534 µs and 230 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-grantees            | 3 ms, 326 µs and 908 ns               | 0.00%      |
| writing_sink_crate_toml_aps-dag-login_sessions     | 267 µs and 135 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-login_sessions      | 290 µs and 710 ns                     | 0.00%      |
| writing_sink_crate_toml_aps-dag-resources          | 337 µs and 177 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-resources           | 2 ms, 787 µs and 749 ns               | 0.00%      |
| writing_sink_crate_toml_aps-dag-users              | 235 µs and 685 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-users               | 1 ms, 412 µs and 380 ns               | 0.00%      |
| writing_sink_crate_toml_aps-dag-value_declarations | 300 µs and 959 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-value_declarations  | 1 ms, 579 µs and 155 ns               | 0.00%      |
| writing_sink_crate_toml_aps-dag-values             | 271 µs and 42 ns                      | 0.00%      |
| writing_sink_crate_lib_aps-dag-values              | 1 ms, 206 µs and 941 ns               | 0.00%      |
| workspace_toml                                     | 16 seconds, 22 ms, 18 µs and 561 ns   | 20.92%     |
| workspace_rustfmt                                  | 335 µs and 183 ns                     | 0.00%      |
