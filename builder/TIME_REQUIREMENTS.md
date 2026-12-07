# Time Report for APS Generation

The total time spent on all tasks was 17 minutes.
The slowest task was `Schema Validation` which took 13 minutes, 43 seconds, 727 ms, 225 µs and 65 ns (80.25% of all time).

| name                               | time                                             | percentage |
|------------------------------------|--------------------------------------------------|------------|
| Database Introspection             | 3 seconds, 904 ms, 18 µs and 392 ns              | 0.38%      |
| Schema Validation                  | 13 minutes, 43 seconds, 727 ms, 225 µs and 65 ns | 80.25%     |
| SQL Workspace Generation           | 2 minutes, 9 seconds, 884 ms, 107 µs and 470 ns  | 12.65%     |
| TOML Formatting                    | 69 ms, 609 µs and 77 ns                          | 0.01%      |
| Code Formatting (1)                | 890 ms, 824 µs and 312 ns                        | 0.09%      |
| Clippy Fixes                       | 1 minute, 3 seconds, 788 ms, 452 µs and 673 ns   | 6.21%      |
| Code Formatting (2)                | 491 ms, 629 µs and 129 ns                        | 0.05%      |
| Workspace Dependency Visualization | 1 second, 834 ms, 275 µs and 643 ns              | 0.18%      |
| DAG Structure Visualization        | 1 second, 887 ms, 261 µs and 416 ns              | 0.18%      |

## Time Report for SQL Workspace Generation

The total time spent on all tasks was 2 minutes.
The slowest task was `writing_crate_lib` which took 1 minute, 5 seconds, 323 ms, 419 µs and 516 ns (50.29% of all time).

| name                                      | time                                           | percentage |
|-------------------------------------------|------------------------------------------------|------------|
| writing_enum_crate                        | 11 ms, 551 µs and 920 ns                       | 0.01%      |
| writing_crate_toml                        | 24 seconds, 516 ms, 38 µs and 541 ns           | 18.88%     |
| writing_crate_lib                         | 1 minute, 5 seconds, 323 ms, 419 µs and 516 ns | 50.29%     |
| writing_sink_crate_toml                   | 567 µs and 893 ns                              | 0.00%      |
| writing_sink_crate_lib                    | 5 seconds, 644 ms, 459 µs and 704 ns           | 4.35%      |
| writing_sink_crate_toml_aps-dag-grantees  | 572 µs and 210 ns                              | 0.00%      |
| writing_sink_crate_lib_aps-dag-grantees   | 2 ms, 878 µs and 658 ns                        | 0.00%      |
| writing_sink_crate_toml_aps-dag-resources | 414 µs and 934 ns                              | 0.00%      |
| writing_sink_crate_lib_aps-dag-resources  | 2 ms, 559 µs and 786 ns                        | 0.00%      |
| writing_sink_crate_toml_aps-dag-users     | 321 µs and 66 ns                               | 0.00%      |
| writing_sink_crate_lib_aps-dag-users      | 1 ms, 306 µs and 659 ns                        | 0.00%      |
| workspace_toml                            | 34 seconds, 379 ms, 636 µs and 154 ns          | 26.47%     |
| workspace_rustfmt                         | 380 µs and 429 ns                              | 0.00%      |
