# Time Report for APS Generation

The total time spent on all tasks was 12 minutes.
The slowest task was `Schema Validation` which took 9 minutes, 39 seconds, 878 ms, 762 µs and 546 ns (77.60% of all time).

| name                               | time                                             | percentage |
|------------------------------------|--------------------------------------------------|------------|
| Database Introspection             | 2 seconds, 320 ms, 69 µs and 596 ns              | 0.31%      |
| Schema Validation                  | 9 minutes, 39 seconds, 878 ms, 762 µs and 546 ns | 77.60%     |
| SQL Workspace Generation           | 1 minute, 24 seconds, 555 ms, 152 µs and 352 ns  | 11.31%     |
| TOML Formatting                    | 894 ms, 144 µs and 468 ns                        | 0.12%      |
| Code Formatting (1)                | 1 second, 380 ms, 502 µs and 568 ns              | 0.18%      |
| Clippy Fixes                       | 1 minute, 15 seconds, 887 ms, 144 µs and 271 ns  | 10.15%     |
| Code Formatting (2)                | 470 ms, 465 µs and 880 ns                        | 0.06%      |
| Workspace Dependency Visualization | 949 ms, 92 µs and 390 ns                         | 0.13%      |
| DAG Structure Visualization        | 965 ms, 245 µs and 792 ns                        | 0.13%      |

## Time Report for SQL Workspace Generation

The total time spent on all tasks was a minute.
The slowest task was `writing_crate_lib` which took 46 seconds, 736 ms, 262 µs and 170 ns (55.27% of all time).

| name                                      | time                                  | percentage |
|-------------------------------------------|---------------------------------------|------------|
| writing_enum_crate                        | 15 ms, 810 µs and 495 ns              | 0.02%      |
| writing_crate_toml                        | 17 seconds, 954 ms, 887 µs and 781 ns | 21.23%     |
| writing_crate_lib                         | 46 seconds, 736 ms, 262 µs and 170 ns | 55.27%     |
| writing_sink_crate_toml                   | 506 µs and 27 ns                      | 0.00%      |
| writing_sink_crate_lib                    | 4 seconds, 261 ms, 32 µs and 987 ns   | 5.04%      |
| writing_sink_crate_toml_aps-dag-grantees  | 498 µs and 983 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-grantees   | 2 ms, 912 µs and 798 ns               | 0.00%      |
| writing_sink_crate_toml_aps-dag-resources | 441 µs and 855 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-resources  | 2 ms, 342 µs and 449 ns               | 0.00%      |
| writing_sink_crate_toml_aps-dag-users     | 335 µs and 624 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-users      | 2 ms, 555 µs and 582 ns               | 0.00%      |
| workspace_toml                            | 15 seconds, 577 ms, 191 µs and 684 ns | 18.42%     |
| workspace_rustfmt                         | 373 µs and 917 ns                     | 0.00%      |
