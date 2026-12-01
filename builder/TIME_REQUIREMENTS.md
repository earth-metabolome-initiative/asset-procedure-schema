# Time Report for APS Generation

The total time spent on all tasks was 37 minutes.
The slowest task was `Schema Validation` which took 24 minutes, 21 seconds, 792 ms, 586 µs and 600 ns (65.29% of all time).

| name                               | time                                              | percentage |
|------------------------------------|---------------------------------------------------|------------|
| Database Introspection             | 7 seconds, 67 ms, 656 µs and 381 ns               | 0.32%      |
| Schema Validation                  | 24 minutes, 21 seconds, 792 ms, 586 µs and 600 ns | 65.29%     |
| SQL Workspace Generation           | 1 minute, 45 seconds, 769 ms, 274 µs and 262 ns   | 4.72%      |
| TOML Formatting                    | 6 seconds, 865 ms, 983 µs and 280 ns              | 0.31%      |
| Code Formatting (1)                | 1 second, 630 ms, 102 µs and 15 ns                | 0.07%      |
| Clippy Fixes                       | 10 minutes, 51 seconds, 277 ms, 347 µs and 47 ns  | 29.09%     |
| Code Formatting (2)                | 987 ms, 443 µs and 308 ns                         | 0.04%      |
| Workspace Dependency Visualization | 1 second, 728 ms, 777 µs and 686 ns               | 0.08%      |
| DAG Structure Visualization        | 1 second, 643 ms, 846 µs and 742 ns               | 0.07%      |

## Time Report for SQL Workspace Generation

The total time spent on all tasks was 2 minutes.
The slowest task was `writing_crate_lib` which took 1 minute, 420 ms, 445 µs and 469 ns (57.12% of all time).

| name                                      | time                                 | percentage |
|-------------------------------------------|--------------------------------------|------------|
| writing_enum_crate                        | 11 ms, 187 µs and 668 ns             | 0.01%      |
| writing_crate_toml                        | 21 seconds, 91 ms, 85 µs and 119 ns  | 19.94%     |
| writing_crate_lib                         | 1 minute, 420 ms, 445 µs and 469 ns  | 57.12%     |
| writing_sink_crate_toml                   | 2 ms, 612 µs and 729 ns              | 0.00%      |
| writing_sink_crate_lib                    | 5 seconds, 330 ms, 766 µs and 897 ns | 5.04%      |
| writing_sink_crate_toml_aps-dag-grantees  | 2 ms, 236 µs and 818 ns              | 0.00%      |
| writing_sink_crate_lib_aps-dag-grantees   | 3 ms, 652 µs and 83 ns               | 0.00%      |
| writing_sink_crate_toml_aps-dag-resources | 2 ms, 174 µs and 541 ns              | 0.00%      |
| writing_sink_crate_lib_aps-dag-resources  | 3 ms, 77 µs and 718 ns               | 0.00%      |
| writing_sink_crate_toml_aps-dag-users     | 2 ms, 70 µs and 634 ns               | 0.00%      |
| writing_sink_crate_lib_aps-dag-users      | 3 ms, 219 µs and 295 ns              | 0.00%      |
| workspace_toml                            | 18 seconds, 887 ms, 22 µs and 794 ns | 17.86%     |
| workspace_rustfmt                         | 9 ms, 722 µs and 497 ns              | 0.01%      |
