# Time Report for APS Generation

The total time spent on all tasks was 6 minutes.
The slowest task was `Schema Validation` which took 3 minutes, 29 seconds, 580 ms, 85 µs and 502 ns (52.03% of all time).

| name                               | time                                             | percentage |
|------------------------------------|--------------------------------------------------|------------|
| Database Introspection             | 2 seconds, 348 ms, 364 µs and 242 ns             | 0.58%      |
| Schema Validation                  | 3 minutes, 29 seconds, 580 ms, 85 µs and 502 ns  | 52.03%     |
| SQL Workspace Generation           | 57 seconds, 800 ms, 327 µs and 788 ns            | 14.35%     |
| TOML Formatting                    | 480 ms, 351 µs and 715 ns                        | 0.12%      |
| Code Formatting (1)                | 307 ms, 234 µs and 70 ns                         | 0.08%      |
| Clippy Fixes                       | 2 minutes, 10 seconds, 691 ms, 243 µs and 856 ns | 32.45%     |
| Code Formatting (2)                | 235 ms, 879 µs and 869 ns                        | 0.06%      |
| Workspace Dependency Visualization | 669 ms, 630 µs and 475 ns                        | 0.17%      |
| DAG Structure Visualization        | 659 ms, 319 µs and 814 ns                        | 0.16%      |

## Time Report for SQL Workspace Generation

The total time spent on all tasks was a minute.
The slowest task was `writing_crate_lib` which took 29 seconds, 269 ms, 652 µs and 864 ns (50.64% of all time).

| name                                      | time                                  | percentage |
|-------------------------------------------|---------------------------------------|------------|
| writing_enum_crate                        | 4 ms, 801 µs and 105 ns               | 0.01%      |
| writing_crate_toml                        | 14 seconds, 437 ms, 452 µs and 851 ns | 24.98%     |
| writing_crate_lib                         | 29 seconds, 269 ms, 652 µs and 864 ns | 50.64%     |
| writing_sink_crate_toml                   | 355 µs and 51 ns                      | 0.00%      |
| writing_sink_crate_lib                    | 3 seconds, 73 ms, 677 µs and 74 ns    | 5.32%      |
| writing_sink_crate_toml_aps-dag-grantees  | 395 µs and 628 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-grantees   | 1 ms, 909 µs and 49 ns                | 0.00%      |
| writing_sink_crate_toml_aps-dag-resources | 306 µs and 269 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-resources  | 1 ms, 612 µs and 498 ns               | 0.00%      |
| workspace_toml                            | 11 seconds, 10 ms and 427 ns          | 19.05%     |
| workspace_rustfmt                         | 164 µs and 972 ns                     | 0.00%      |
