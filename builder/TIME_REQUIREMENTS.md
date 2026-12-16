# Time Report for APS Generation

The total time spent on all tasks was 28 minutes.
The slowest task was `Schema Validation` which took 23 minutes, 35 seconds, 560 ms, 176 µs and 810 ns (81.76% of all time).

| name                               | time                                              | percentage |
|------------------------------------|---------------------------------------------------|------------|
| Database Introspection             | 1 second, 150 ms, 70 µs and 413 ns                | 0.07%      |
| Schema Validation                  | 23 minutes, 35 seconds, 560 ms, 176 µs and 810 ns | 81.76%     |
| SQL Workspace Generation           | 1 minute, 15 seconds, 259 ms, 85 µs and 932 ns    | 4.35%      |
| TOML Formatting                    | 502 ms, 285 µs and 366 ns                         | 0.03%      |
| Code Formatting (1)                | 919 ms, 147 µs and 248 ns                         | 0.05%      |
| Clippy Fixes                       | 3 minutes, 53 seconds, 836 ms, 677 µs and 63 ns   | 13.51%     |
| Code Formatting (2)                | 596 ms, 882 µs and 384 ns                         | 0.03%      |
| Workspace Dependency Visualization | 1 second, 699 ms, 849 µs and 763 ns               | 0.10%      |
| DAG Structure Visualization        | 1 second, 802 ms, 373 µs and 221 ns               | 0.10%      |

## Time Report for SQL Workspace Generation

The total time spent on all tasks was a minute.
The slowest task was `writing_crate_lib` which took 40 seconds, 396 ms, 65 µs and 665 ns (53.68% of all time).

| name                                               | time                                  | percentage |
|----------------------------------------------------|---------------------------------------|------------|
| writing_enum_crate                                 | 22 ms, 306 µs and 751 ns              | 0.03%      |
| writing_crate_toml                                 | 15 seconds, 619 ms, 793 µs and 908 ns | 20.75%     |
| writing_crate_lib                                  | 40 seconds, 396 ms, 65 µs and 665 ns  | 53.68%     |
| writing_sink_crate_toml                            | 659 µs and 376 ns                     | 0.00%      |
| writing_sink_crate_lib                             | 3 seconds, 459 ms, 117 µs and 821 ns  | 4.60%      |
| writing_sink_crate_toml_aps-dag-grantees           | 852 µs and 441 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-grantees            | 5 ms, 49 µs and 907 ns                | 0.01%      |
| writing_sink_crate_toml_aps-dag-login_sessions     | 393 µs and 895 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-login_sessions      | 300 µs and 768 ns                     | 0.00%      |
| writing_sink_crate_toml_aps-dag-resources          | 404 µs and 154 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-resources           | 3 ms, 935 µs and 711 ns               | 0.01%      |
| writing_sink_crate_toml_aps-dag-users              | 419 µs and 453 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-users               | 2 ms, 20 µs and 650 ns                | 0.00%      |
| writing_sink_crate_toml_aps-dag-value_declarations | 390 µs and 659 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-value_declarations  | 1 ms, 986 µs and 24 ns                | 0.00%      |
| writing_sink_crate_toml_aps-dag-values             | 328 µs and 521 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-values              | 1 ms, 431 µs and 356 ns               | 0.00%      |
| workspace_toml                                     | 15 seconds, 743 ms, 188 µs and 429 ns | 20.92%     |
| workspace_rustfmt                                  | 440 µs and 443 ns                     | 0.00%      |
