# Time Report for APS Generation

The total time spent on all tasks was 24 minutes.
The slowest task was `Schema Validation` which took 17 minutes, 7 seconds, 130 ms, 497 µs and 481 ns (70.39% of all time).

| name                               | time                                             | percentage |
|------------------------------------|--------------------------------------------------|------------|
| Database Introspection             | 1 second, 104 ms, 631 µs and 328 ns              | 0.08%      |
| Schema Validation                  | 17 minutes, 7 seconds, 130 ms, 497 µs and 481 ns | 70.39%     |
| SQL Workspace Generation           | 1 minute, 5 seconds, 199 ms, 207 µs and 328 ns   | 4.47%      |
| TOML Formatting                    | 1 second, 536 ms, 204 µs and 480 ns              | 0.11%      |
| Code Formatting (1)                | 852 ms, 428 µs and 95 ns                         | 0.06%      |
| Clippy Fixes                       | 6 minutes, 466 ms, 174 µs and 16 ns              | 24.70%     |
| Code Formatting (2)                | 522 ms, 363 µs and 886 ns                        | 0.04%      |
| Workspace Dependency Visualization | 1 second, 158 ms, 663 µs and 352 ns              | 0.08%      |
| DAG Structure Visualization        | 1 second, 236 ms, 22 µs and 875 ns               | 0.08%      |

## Time Report for SQL Workspace Generation

The total time spent on all tasks was a minute.
The slowest task was `writing_crate_lib` which took 35 seconds, 724 ms, 28 µs and 101 ns (54.79% of all time).

| name                                               | time                                  | percentage |
|----------------------------------------------------|---------------------------------------|------------|
| writing_enum_crate                                 | 22 ms, 834 µs and 212 ns              | 0.04%      |
| writing_crate_toml                                 | 12 seconds, 596 ms, 530 µs and 254 ns | 19.32%     |
| writing_crate_lib                                  | 35 seconds, 724 ms, 28 µs and 101 ns  | 54.79%     |
| writing_sink_crate_toml                            | 2 ms, 147 µs and 462 ns               | 0.00%      |
| writing_sink_crate_lib                             | 3 seconds, 567 ms, 886 µs and 384 ns  | 5.47%      |
| writing_sink_crate_toml_aps-dag-grantees           | 849 µs and 979 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-grantees            | 5 ms, 880 µs and 192 ns               | 0.01%      |
| writing_sink_crate_toml_aps-dag-login_sessions     | 466 µs and 949 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-login_sessions      | 481 µs and 918 ns                     | 0.00%      |
| writing_sink_crate_toml_aps-dag-resources          | 832 µs and 116 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-resources           | 5 ms, 257 µs and 15 ns                | 0.01%      |
| writing_sink_crate_toml_aps-dag-users              | 581 µs and 107 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-users               | 2 ms, 442 µs and 704 ns               | 0.00%      |
| writing_sink_crate_toml_aps-dag-value_declarations | 440 µs and 890 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-value_declarations  | 420 µs and 551 ns                     | 0.00%      |
| workspace_toml                                     | 13 seconds, 267 ms, 619 µs and 306 ns | 20.35%     |
| workspace_rustfmt                                  | 508 µs and 188 ns                     | 0.00%      |
