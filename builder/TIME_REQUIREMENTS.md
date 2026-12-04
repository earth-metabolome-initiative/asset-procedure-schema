# Time Report for APS Generation

The total time spent on all tasks was 16 minutes.
The slowest task was `Schema Validation` which took 13 minutes, 23 seconds, 268 ms, 985 µs and 975 ns (81.46% of all time).

| name                               | time                                              | percentage |
|------------------------------------|---------------------------------------------------|------------|
| Database Introspection             | 3 seconds, 844 ms, 933 µs and 605 ns              | 0.39%      |
| Schema Validation                  | 13 minutes, 23 seconds, 268 ms, 985 µs and 975 ns | 81.46%     |
| SQL Workspace Generation           | 1 minute, 46 seconds, 781 ms, 950 µs and 773 ns   | 10.83%     |
| TOML Formatting                    | 62 ms, 462 µs and 359 ns                          | 0.01%      |
| Code Formatting (1)                | 832 ms, 373 µs and 500 ns                         | 0.08%      |
| Clippy Fixes                       | 1 minute, 7 seconds, 735 ms, 390 µs and 989 ns    | 6.87%      |
| Code Formatting (2)                | 502 ms, 611 µs and 225 ns                         | 0.05%      |
| Workspace Dependency Visualization | 1 second, 596 ms, 332 µs and 247 ns               | 0.16%      |
| DAG Structure Visualization        | 1 second, 478 ms, 960 µs and 463 ns               | 0.15%      |

## Time Report for SQL Workspace Generation

The total time spent on all tasks was 2 minutes.
The slowest task was `writing_crate_lib` which took 59 seconds, 92 ms, 720 µs and 735 ns (55.34% of all time).

| name                                      | time                                  | percentage |
|-------------------------------------------|---------------------------------------|------------|
| writing_enum_crate                        | 10 ms, 98 µs and 32 ns                | 0.01%      |
| writing_crate_toml                        | 23 seconds, 591 ms, 779 µs and 444 ns | 22.09%     |
| writing_crate_lib                         | 59 seconds, 92 ms, 720 µs and 735 ns  | 55.34%     |
| writing_sink_crate_toml                   | 731 µs and 92 ns                      | 0.00%      |
| writing_sink_crate_lib                    | 5 seconds, 63 ms, 56 µs and 983 ns    | 4.74%      |
| writing_sink_crate_toml_aps-dag-grantees  | 540 µs and 912 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-grantees   | 2 ms, 547 µs and 414 ns               | 0.00%      |
| writing_sink_crate_toml_aps-dag-resources | 284 µs and 768 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-resources  | 1 ms, 950 µs and 45 ns                | 0.00%      |
| writing_sink_crate_toml_aps-dag-users     | 213 µs and 253 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-users      | 999 µs and 178 ns                     | 0.00%      |
| workspace_toml                            | 19 seconds, 16 ms, 823 µs and 518 ns  | 17.81%     |
| workspace_rustfmt                         | 205 µs and 399 ns                     | 0.00%      |
