# Time Report for APS Generation

The total time spent on all tasks was 13 minutes.
The slowest task was `Schema Validation` which took 10 minutes, 21 seconds, 110 ms, 597 µs and 227 ns (76.30% of all time).

| name                               | time                                              | percentage |
|------------------------------------|---------------------------------------------------|------------|
| Database Introspection             | 2 seconds, 2 ms, 596 µs and 967 ns                | 0.25%      |
| Schema Validation                  | 10 minutes, 21 seconds, 110 ms, 597 µs and 227 ns | 76.30%     |
| SQL Workspace Generation           | 1 minute, 29 seconds, 872 ms, 151 µs and 788 ns   | 11.04%     |
| TOML Formatting                    | 567 ms, 673 µs and 574 ns                         | 0.07%      |
| Code Formatting (1)                | 818 ms, 88 µs and 431 ns                          | 0.10%      |
| Clippy Fixes                       | 1 minute, 37 seconds, 346 ms, 429 µs and 514 ns   | 11.96%     |
| Code Formatting (2)                | 466 ms, 389 µs and 457 ns                         | 0.06%      |
| Workspace Dependency Visualization | 898 ms, 471 µs and 217 ns                         | 0.11%      |
| DAG Structure Visualization        | 916 ms, 304 µs and 621 ns                         | 0.11%      |

## Time Report for SQL Workspace Generation

The total time spent on all tasks was a minute.
The slowest task was `writing_crate_lib` which took 46 seconds, 52 ms, 615 µs and 23 ns (51.24% of all time).

| name                                      | time                                  | percentage |
|-------------------------------------------|---------------------------------------|------------|
| writing_enum_crate                        | 6 seconds, 142 ms, 52 µs and 37 ns    | 6.83%      |
| writing_crate_toml                        | 16 seconds, 640 ms, 123 µs and 913 ns | 18.52%     |
| writing_crate_lib                         | 46 seconds, 52 ms, 615 µs and 23 ns   | 51.24%     |
| writing_sink_crate_toml                   | 512 µs and 709 ns                     | 0.00%      |
| writing_sink_crate_lib                    | 6 seconds, 912 ms, 71 µs and 228 ns   | 7.69%      |
| writing_sink_crate_toml_aps-dag-grantees  | 453 µs and 447 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-grantees   | 2 ms, 188 µs and 785 ns               | 0.00%      |
| writing_sink_crate_toml_aps-dag-resources | 307 µs and 601 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-resources  | 1 ms, 745 µs and 618 ns               | 0.00%      |
| writing_sink_crate_toml_aps-dag-users     | 301 µs and 349 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-users      | 1 ms, 819 µs and 999 ns               | 0.00%      |
| workspace_toml                            | 14 seconds, 117 ms, 764 µs and 89 ns  | 15.71%     |
| workspace_rustfmt                         | 195 µs and 990 ns                     | 0.00%      |
