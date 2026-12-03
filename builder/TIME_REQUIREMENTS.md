# Time Report for APS Generation

The total time spent on all tasks was 14 minutes.
The slowest task was `Schema Validation` which took 9 minutes, 19 seconds, 928 ms, 970 µs and 335 ns (64.63% of all time).

| name                               | time                                             | percentage |
|------------------------------------|--------------------------------------------------|------------|
| Database Introspection             | 1 second, 934 ms, 158 µs and 720 ns              | 0.22%      |
| Schema Validation                  | 9 minutes, 19 seconds, 928 ms, 970 µs and 335 ns | 64.63%     |
| SQL Workspace Generation           | 1 minute, 15 seconds, 565 ms, 73 µs and 291 ns   | 8.72%      |
| TOML Formatting                    | 555 ms, 384 µs and 223 ns                        | 0.06%      |
| Code Formatting (1)                | 795 ms, 7 µs and 540 ns                          | 0.09%      |
| Clippy Fixes                       | 3 minutes, 45 seconds, 163 ms, 227 µs and 886 ns | 25.99%     |
| Code Formatting (2)                | 457 ms, 77 µs and 483 ns                         | 0.05%      |
| Workspace Dependency Visualization | 944 ms, 657 µs and 663 ns                        | 0.11%      |
| DAG Structure Visualization        | 1 second, 35 ms, 423 µs and 960 ns               | 0.12%      |

## Time Report for SQL Workspace Generation

The total time spent on all tasks was a minute.
The slowest task was `writing_crate_lib` which took 42 seconds, 36 ms, 393 µs and 231 ns (55.63% of all time).

| name                                      | time                                 | percentage |
|-------------------------------------------|--------------------------------------|------------|
| writing_enum_crate                        | 7 ms, 294 µs and 971 ns              | 0.01%      |
| writing_crate_toml                        | 15 seconds, 409 ms, 68 µs and 211 ns | 20.39%     |
| writing_crate_lib                         | 42 seconds, 36 ms, 393 µs and 231 ns | 55.63%     |
| writing_sink_crate_toml                   | 527 µs and 597 ns                    | 0.00%      |
| writing_sink_crate_lib                    | 4 seconds, 11 ms, 533 µs and 784 ns  | 5.31%      |
| writing_sink_crate_toml_aps-dag-grantees  | 410 µs and 175 ns                    | 0.00%      |
| writing_sink_crate_lib_aps-dag-grantees   | 2 ms, 363 µs and 716 ns              | 0.00%      |
| writing_sink_crate_toml_aps-dag-resources | 281 µs and 101 ns                    | 0.00%      |
| writing_sink_crate_lib_aps-dag-resources  | 1 ms, 692 µs and 848 ns              | 0.00%      |
| writing_sink_crate_toml_aps-dag-users     | 307 µs and 271 ns                    | 0.00%      |
| writing_sink_crate_lib_aps-dag-users      | 1 ms, 717 µs and 895 ns              | 0.00%      |
| workspace_toml                            | 14 seconds, 93 ms, 262 µs and 4 ns   | 18.65%     |
| workspace_rustfmt                         | 220 µs and 487 ns                    | 0.00%      |
