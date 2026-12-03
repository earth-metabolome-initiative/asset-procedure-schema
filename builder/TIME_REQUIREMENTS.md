# Time Report for APS Generation

The total time spent on all tasks was 10 minutes.
The slowest task was `Schema Validation` which took 7 minutes, 12 seconds, 962 ms, 245 µs and 225 ns (71.11% of all time).

| name                               | time                                             | percentage |
|------------------------------------|--------------------------------------------------|------------|
| Database Introspection             | 2 seconds, 68 ms, 132 µs and 179 ns              | 0.34%      |
| Schema Validation                  | 7 minutes, 12 seconds, 962 ms, 245 µs and 225 ns | 71.11%     |
| SQL Workspace Generation           | 1 minute, 40 seconds, 458 ms, 170 µs and 120 ns  | 16.50%     |
| TOML Formatting                    | 588 ms, 784 µs and 548 ns                        | 0.10%      |
| Code Formatting (1)                | 802 ms, 173 µs and 748 ns                        | 0.13%      |
| Clippy Fixes                       | 1 minute, 7 seconds, 392 ms, 131 µs and 620 ns   | 11.07%     |
| Code Formatting (2)                | 892 ms, 100 µs and 679 ns                        | 0.15%      |
| Workspace Dependency Visualization | 1 second, 845 ms, 986 µs and 229 ns              | 0.30%      |
| DAG Structure Visualization        | 1 second, 865 ms, 918 µs and 56 ns               | 0.31%      |

## Time Report for SQL Workspace Generation

The total time spent on all tasks was 2 minutes.
The slowest task was `writing_crate_lib` which took 59 seconds, 473 ms, 996 µs and 93 ns (59.20% of all time).

| name                                      | time                                  | percentage |
|-------------------------------------------|---------------------------------------|------------|
| writing_enum_crate                        | 8 ms, 81 µs and 437 ns                | 0.01%      |
| writing_crate_toml                        | 22 seconds, 204 ms, 295 µs and 363 ns | 22.10%     |
| writing_crate_lib                         | 59 seconds, 473 ms, 996 µs and 93 ns  | 59.20%     |
| writing_sink_crate_toml                   | 490 µs and 808 ns                     | 0.00%      |
| writing_sink_crate_lib                    | 4 seconds, 148 ms, 151 µs and 608 ns  | 4.13%      |
| writing_sink_crate_toml_aps-dag-grantees  | 636 µs and 222 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-grantees   | 4 ms, 125 µs and 439 ns               | 0.00%      |
| writing_sink_crate_toml_aps-dag-resources | 503 µs and 382 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-resources  | 3 ms, 627 µs and 428 ns               | 0.00%      |
| writing_sink_crate_toml_aps-dag-users     | 537 µs and 255 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-users      | 4 ms, 48 µs and 503 ns                | 0.00%      |
| workspace_toml                            | 14 seconds, 609 ms, 466 µs and 725 ns | 14.54%     |
| workspace_rustfmt                         | 209 µs and 857 ns                     | 0.00%      |
