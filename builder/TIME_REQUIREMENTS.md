# Time Report for APS Generation

The total time spent on all tasks was 9 minutes.
The slowest task was `Schema Validation` which took 6 minutes, 50 seconds, 989 ms, 543 µs and 550 ns (75.48% of all time).

| name                               | time                                             | percentage |
|------------------------------------|--------------------------------------------------|------------|
| Database Introspection             | 2 seconds, 87 ms, 423 µs and 116 ns              | 0.38%      |
| Schema Validation                  | 6 minutes, 50 seconds, 989 ms, 543 µs and 550 ns | 75.48%     |
| SQL Workspace Generation           | 1 minute, 18 seconds, 203 ms, 508 µs and 199 ns  | 14.36%     |
| TOML Formatting                    | 577 ms, 440 µs and 312 ns                        | 0.11%      |
| Code Formatting (1)                | 809 ms, 85 µs and 602 ns                         | 0.15%      |
| Clippy Fixes                       | 48 seconds, 932 ms, 15 µs and 300 ns             | 8.99%      |
| Code Formatting (2)                | 609 ms, 657 µs and 97 ns                         | 0.11%      |
| Workspace Dependency Visualization | 1 second, 275 ms, 834 µs and 920 ns              | 0.23%      |
| DAG Structure Visualization        | 985 ms, 508 µs and 261 ns                        | 0.18%      |

## Time Report for SQL Workspace Generation

The total time spent on all tasks was a minute.
The slowest task was `writing_crate_lib` which took 42 seconds, 245 ms, 246 µs and 835 ns (54.02% of all time).

| name                                      | time                                  | percentage |
|-------------------------------------------|---------------------------------------|------------|
| writing_enum_crate                        | 7 ms, 975 µs and 937 ns               | 0.01%      |
| writing_crate_toml                        | 15 seconds, 159 ms, 688 µs and 726 ns | 19.38%     |
| writing_crate_lib                         | 42 seconds, 245 ms, 246 µs and 835 ns | 54.02%     |
| writing_sink_crate_toml                   | 386 µs and 440 ns                     | 0.00%      |
| writing_sink_crate_lib                    | 3 seconds, 933 ms, 56 µs and 674 ns   | 5.03%      |
| writing_sink_crate_toml_aps-dag-grantees  | 383 µs and 304 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-grantees   | 2 ms, 317 µs and 21 ns                | 0.00%      |
| writing_sink_crate_toml_aps-dag-resources | 250 µs and 664 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-resources  | 1 ms, 598 µs and 341 ns               | 0.00%      |
| writing_sink_crate_toml_aps-dag-users     | 248 µs and 670 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-users      | 1 ms, 660 µs and 990 ns               | 0.00%      |
| workspace_toml                            | 16 seconds, 850 ms, 529 µs and 234 ns | 21.55%     |
| workspace_rustfmt                         | 165 µs and 363 ns                     | 0.00%      |
