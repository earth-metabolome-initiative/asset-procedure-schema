# Time Report for APS Generation

The total time spent on all tasks was 17 minutes.
The slowest task was `Schema Validation` which took 10 minutes, 6 seconds, 690 ms, 727 µs and 249 ns (56.60% of all time).

| name                               | time                                             | percentage |
|------------------------------------|--------------------------------------------------|------------|
| Database Introspection             | 3 seconds, 278 ms, 798 µs and 316 ns             | 0.31%      |
| Schema Validation                  | 10 minutes, 6 seconds, 690 ms, 727 µs and 249 ns | 56.60%     |
| SQL Workspace Generation           | 1 minute, 31 seconds, 15 ms, 564 µs and 503 ns   | 8.49%      |
| TOML Formatting                    | 641 ms, 282 µs and 308 ns                        | 0.06%      |
| Code Formatting (1)                | 975 ms, 176 µs and 442 ns                        | 0.09%      |
| Clippy Fixes                       | 6 minutes, 6 seconds, 488 ms, 284 µs and 328 ns  | 34.19%     |
| Code Formatting (2)                | 639 ms, 939 µs and 57 ns                         | 0.06%      |
| Workspace Dependency Visualization | 1 second, 121 ms, 650 µs and 873 ns              | 0.10%      |
| DAG Structure Visualization        | 1 second, 102 ms, 61 µs and 155 ns               | 0.10%      |

## Time Report for SQL Workspace Generation

The total time spent on all tasks was 2 minutes.
The slowest task was `writing_crate_lib` which took 50 seconds, 812 ms, 98 µs and 971 ns (55.83% of all time).

| name                                      | time                                  | percentage |
|-------------------------------------------|---------------------------------------|------------|
| writing_enum_crate                        | 6 ms, 532 µs and 699 ns               | 0.01%      |
| writing_crate_toml                        | 18 seconds, 678 ms, 580 µs and 70 ns  | 20.52%     |
| writing_crate_lib                         | 50 seconds, 812 ms, 98 µs and 971 ns  | 55.83%     |
| writing_sink_crate_toml                   | 548 µs and 917 ns                     | 0.00%      |
| writing_sink_crate_lib                    | 4 seconds, 799 ms, 433 µs and 739 ns  | 5.27%      |
| writing_sink_crate_toml_aps-dag-grantees  | 501 µs and 197 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-grantees   | 3 ms, 138 µs and 222 ns               | 0.00%      |
| writing_sink_crate_toml_aps-dag-resources | 365 µs and 40 ns                      | 0.00%      |
| writing_sink_crate_lib_aps-dag-resources  | 1 ms, 779 µs and 33 ns                | 0.00%      |
| writing_sink_crate_toml_aps-dag-users     | 272 µs and 234 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-users      | 2 ms, 319 µs and 996 ns               | 0.00%      |
| workspace_toml                            | 16 seconds, 709 ms, 791 µs and 100 ns | 18.36%     |
| workspace_rustfmt                         | 203 µs and 285 ns                     | 0.00%      |
