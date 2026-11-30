# Time Report for APS Generation

The total time spent on all tasks was 12 minutes.
The slowest task was `Schema Validation` which took 10 minutes, 9 seconds, 532 ms, 288 µs and 957 ns (82.37% of all time).

| name                               | time                                             | percentage |
|------------------------------------|--------------------------------------------------|------------|
| Database Introspection             | 1 second, 825 ms, 74 µs and 396 ns               | 0.25%      |
| Schema Validation                  | 10 minutes, 9 seconds, 532 ms, 288 µs and 957 ns | 82.37%     |
| SQL Workspace Generation           | 54 seconds, 758 ms, 378 µs and 219 ns            | 7.40%      |
| TOML Formatting                    | 498 ms, 733 µs and 667 ns                        | 0.07%      |
| Code Formatting (1)                | 300 ms, 514 µs and 188 ns                        | 0.04%      |
| Clippy Fixes                       | 1 minute, 11 seconds, 405 ms, 348 µs and 777 ns  | 9.65%      |
| Code Formatting (2)                | 248 ms, 108 µs and 774 ns                        | 0.03%      |
| Workspace Dependency Visualization | 730 ms, 576 µs and 502 ns                        | 0.10%      |
| DAG Structure Visualization        | 710 ms, 897 µs and 165 ns                        | 0.10%      |

## Time Report for SQL Workspace Generation

The total time spent on all tasks was a minute.
The slowest task was `writing_crate_lib` which took 28 seconds, 66 ms, 225 µs and 890 ns (51.25% of all time).

| name                                      | time                                  | percentage |
|-------------------------------------------|---------------------------------------|------------|
| writing_enum_crate                        | 4 ms, 708 µs and 309 ns               | 0.01%      |
| writing_crate_toml                        | 12 seconds, 153 ms, 435 µs and 365 ns | 22.19%     |
| writing_crate_lib                         | 28 seconds, 66 ms, 225 µs and 890 ns  | 51.25%     |
| writing_sink_crate_toml                   | 399 µs and 805 ns                     | 0.00%      |
| writing_sink_crate_lib                    | 3 seconds, 236 ms, 655 µs and 790 ns  | 5.91%      |
| writing_sink_crate_toml_aps-dag-grantees  | 410 µs and 656 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-grantees   | 2 ms, 30 µs and 97 ns                 | 0.00%      |
| writing_sink_crate_toml_aps-dag-resources | 244 µs and 31 ns                      | 0.00%      |
| writing_sink_crate_lib_aps-dag-resources  | 1 ms, 803 µs and 650 ns               | 0.00%      |
| workspace_toml                            | 11 seconds, 292 ms, 280 µs and 859 ns | 20.62%     |
| workspace_rustfmt                         | 183 µs and 767 ns                     | 0.00%      |
