# Time Report for APS Generation

The total time spent on all tasks was 21 minutes.
The slowest task was `Schema Validation` which took 19 minutes, 30 seconds, 100 ms, 78 µs and 101 ns (88.83% of all time).

| name                               | time                                             | percentage |
|------------------------------------|--------------------------------------------------|------------|
| Database Introspection             | 1 second, 69 ms, 422 µs and 460 ns               | 0.08%      |
| Schema Validation                  | 19 minutes, 30 seconds, 100 ms, 78 µs and 101 ns | 88.83%     |
| SQL Workspace Generation           | 1 minute, 21 seconds, 348 ms, 918 µs and 915 ns  | 6.18%      |
| TOML Formatting                    | 521 ms, 599 µs and 674 ns                        | 0.04%      |
| Code Formatting (1)                | 942 ms, 31 µs and 696 ns                         | 0.07%      |
| Clippy Fixes                       | 59 seconds, 271 ms, 260 µs and 612 ns            | 4.50%      |
| Code Formatting (2)                | 591 ms, 973 µs and 333 ns                        | 0.04%      |
| Workspace Dependency Visualization | 1 second, 701 ms, 579 µs and 898 ns              | 0.13%      |
| DAG Structure Visualization        | 1 second, 736 ms, 906 µs and 551 ns              | 0.13%      |

## Time Report for SQL Workspace Generation

The total time spent on all tasks was a minute.
The slowest task was `writing_crate_lib` which took 42 seconds, 204 ms, 57 µs and 304 ns (51.88% of all time).

| name                                               | time                                  | percentage |
|----------------------------------------------------|---------------------------------------|------------|
| writing_enum_crate                                 | 18 ms, 160 µs and 515 ns              | 0.02%      |
| writing_crate_toml                                 | 16 seconds, 260 ms, 484 µs and 169 ns | 19.99%     |
| writing_crate_lib                                  | 42 seconds, 204 ms, 57 µs and 304 ns  | 51.88%     |
| writing_sink_crate_toml                            | 908 µs and 677 ns                     | 0.00%      |
| writing_sink_crate_lib                             | 3 seconds, 805 ms, 282 µs and 81 ns   | 4.68%      |
| writing_sink_crate_toml_aps-dag-grantees           | 535 µs and 281 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-grantees            | 2 ms, 943 µs and 780 ns               | 0.00%      |
| writing_sink_crate_toml_aps-dag-login_sessions     | 200 µs and 869 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-login_sessions      | 230 µs and 676 ns                     | 0.00%      |
| writing_sink_crate_toml_aps-dag-resources          | 379 µs and 296 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-resources           | 2 ms, 442 µs and 913 ns               | 0.00%      |
| writing_sink_crate_toml_aps-dag-users              | 269 µs and 820 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-users               | 1 ms, 55 µs and 474 ns                | 0.00%      |
| writing_sink_crate_toml_aps-dag-value_declarations | 236 µs and 787 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-value_declarations  | 1 ms, 183 µs and 525 ns               | 0.00%      |
| writing_sink_crate_toml_aps-dag-values             | 256 µs and 664 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-values              | 997 µs and 134 ns                     | 0.00%      |
| workspace_toml                                     | 19 seconds, 48 ms, 980 µs and 488 ns  | 23.42%     |
| workspace_rustfmt                                  | 313 µs and 462 ns                     | 0.00%      |
