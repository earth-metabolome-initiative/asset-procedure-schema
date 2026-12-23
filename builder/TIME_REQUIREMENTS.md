# Time Report for APS Generation

The total time spent on all tasks was 35 minutes.
The slowest task was `Schema Validation` which took 24 minutes, 33 seconds, 765 ms, 547 µs and 85 ns (68.99% of all time).

| name                               | time                                             | percentage |
|------------------------------------|--------------------------------------------------|------------|
| Database Introspection             | 11 seconds, 108 ms, 859 µs and 64 ns             | 0.52%      |
| Schema Validation                  | 24 minutes, 33 seconds, 765 ms, 547 µs and 85 ns | 68.99%     |
| SQL Workspace Generation           | 3 minutes, 34 seconds, 639 ms, 405 µs and 626 ns | 10.05%     |
| TOML Formatting                    | 151 ms, 93 µs and 607 ns                         | 0.01%      |
| Code Formatting (1)                | 870 ms, 340 µs and 53 ns                         | 0.04%      |
| Clippy Fixes                       | 7 minutes, 7 seconds, 25 ms, 259 µs and 137 ns   | 19.99%     |
| Code Formatting (2)                | 639 ms, 544 µs and 642 ns                        | 0.03%      |
| Workspace Dependency Visualization | 3 seconds, 828 ms, 883 µs and 551 ns             | 0.18%      |
| DAG Structure Visualization        | 4 seconds, 30 ms, 145 µs and 192 ns              | 0.19%      |

## Time Report for SQL Workspace Generation

The total time spent on all tasks was 3 minutes.
The slowest task was `writing_crate_lib` which took 1 minute, 51 seconds, 130 ms, 789 µs and 526 ns (51.78% of all time).

| name                                                       | time                                            | percentage |
|------------------------------------------------------------|-------------------------------------------------|------------|
| writing_enum_crate                                         | 33 ms, 456 µs and 64 ns                         | 0.02%      |
| writing_crate_toml                                         | 47 seconds, 978 ms, 477 µs and 757 ns           | 22.35%     |
| writing_crate_lib                                          | 1 minute, 51 seconds, 130 ms, 789 µs and 526 ns | 51.78%     |
| writing_sink_crate_toml                                    | 1 ms, 94 µs and 700 ns                          | 0.00%      |
| writing_sink_crate_lib                                     | 8 seconds, 227 ms, 908 µs and 747 ns            | 3.83%      |
| writing_sink_crate_toml_aps-dag-connetto_durable_instances | 290 µs and 439 ns                               | 0.00%      |
| writing_sink_crate_lib_aps-dag-connetto_durable_instances  | 338 µs and 610 ns                               | 0.00%      |
| writing_sink_crate_toml_aps-dag-connetto_sync_events       | 292 µs and 202 ns                               | 0.00%      |
| writing_sink_crate_lib_aps-dag-connetto_sync_events        | 330 µs and 275 ns                               | 0.00%      |
| writing_sink_crate_toml_aps-dag-grantees                   | 534 µs and 280 ns                               | 0.00%      |
| writing_sink_crate_lib_aps-dag-grantees                    | 3 ms, 449 µs and 433 ns                         | 0.00%      |
| writing_sink_crate_toml_aps-dag-login_sessions             | 281 µs and 112 ns                               | 0.00%      |
| writing_sink_crate_lib_aps-dag-login_sessions              | 295 µs and 639 ns                               | 0.00%      |
| writing_sink_crate_toml_aps-dag-resources                  | 461 µs and 202 ns                               | 0.00%      |
| writing_sink_crate_lib_aps-dag-resources                   | 2 ms, 865 µs and 979 ns                         | 0.00%      |
| writing_sink_crate_toml_aps-dag-users                      | 311 µs and 479 ns                               | 0.00%      |
| writing_sink_crate_lib_aps-dag-users                       | 1 ms, 310 µs and 818 ns                         | 0.00%      |
| workspace_toml                                             | 47 seconds, 256 ms, 607 µs and 408 ns           | 22.02%     |
| workspace_rustfmt                                          | 309 µs and 956 ns                               | 0.00%      |
