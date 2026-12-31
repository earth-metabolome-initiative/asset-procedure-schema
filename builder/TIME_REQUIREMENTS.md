# Time Report for APS Generation

The total time spent on all tasks was 6 minutes.
The slowest task was `Schema Validation` which took 5 minutes, 59 seconds, 163 ms, 307 µs and 849 ns (93.39% of all time).

| name                               | time                                             | percentage |
|------------------------------------|--------------------------------------------------|------------|
| Database Introspection             | 4 seconds, 550 ms, 234 µs and 126 ns             | 1.18%      |
| Schema Validation                  | 5 minutes, 59 seconds, 163 ms, 307 µs and 849 ns | 93.39%     |
| SQL Workspace Generation           | 19 seconds, 571 ms, 983 µs and 375 ns            | 5.09%      |
| TOML Formatting                    | 520 ms, 148 µs and 348 ns                        | 0.14%      |
| Code Formatting (1)                | 745 ms, 413 µs and 224 ns                        | 0.19%      |
| Workspace Dependency Visualization | 12 ms, 42 µs and 824 ns                          | 0.00%      |
| DAG Structure Visualization        | 8 ms, 467 µs and 499 ns                          | 0.00%      |

## Time Report for SQL Workspace Generation

The total time spent on all tasks was 19 seconds.
The slowest task was `writing_crate_lib` which took 17 seconds, 203 ms, 562 µs and 741 ns (87.90% of all time).

| name                                                       | time                                  | percentage |
|------------------------------------------------------------|---------------------------------------|------------|
| workspace_rustfmt                                          | 72 µs and 437 ns                      | 0.00%      |
| writing_enum_crate                                         | 335 ms, 500 µs and 487 ns             | 1.71%      |
| writing_crate_toml                                         | 663 ms, 770 µs and 667 ns             | 3.39%      |
| writing_crate_lib                                          | 17 seconds, 203 ms, 562 µs and 741 ns | 87.90%     |
| writing_sink_crate_toml                                    | 329 µs and 41 ns                      | 0.00%      |
| writing_sink_crate_lib                                     | 925 ms, 935 µs and 680 ns             | 4.73%      |
| writing_sink_crate_toml_aps-dag-connetto_durable_instances | 40 µs and 356 ns                      | 0.00%      |
| writing_sink_crate_lib_aps-dag-connetto_durable_instances  | 16 ms, 891 µs and 345 ns              | 0.09%      |
| writing_sink_crate_toml_aps-dag-connetto_sync_events       | 41 µs and 509 ns                      | 0.00%      |
| writing_sink_crate_lib_aps-dag-connetto_sync_events        | 15 ms, 364 µs and 931 ns              | 0.08%      |
| writing_sink_crate_toml_aps-dag-grantees                   | 316 µs and 478 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-grantees                    | 24 ms, 563 µs and 801 ns              | 0.13%      |
| writing_sink_crate_toml_aps-dag-login_sessions             | 34 µs and 665 ns                      | 0.00%      |
| writing_sink_crate_lib_aps-dag-login_sessions              | 15 ms, 450 µs and 32 ns               | 0.08%      |
| writing_sink_crate_toml_aps-dag-resources                  | 271 µs and 463 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-resources                   | 21 ms, 933 µs and 782 ns              | 0.11%      |
| writing_sink_crate_toml_aps-dag-users                      | 77 µs and 877 ns                      | 0.00%      |
| writing_sink_crate_lib_aps-dag-users                       | 15 ms, 849 µs and 886 ns              | 0.08%      |
| writing_sink_crate_toml_aps-dag-value_declarations         | 138 µs and 713 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-value_declarations          | 18 ms, 765 µs and 806 ns              | 0.10%      |
| writing_sink_crate_toml_aps-dag-values                     | 100 µs and 711 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-values                      | 17 ms, 494 µs and 575 ns              | 0.09%      |
| workspace_toml                                             | 295 ms, 476 µs and 392 ns             | 1.51%      |
