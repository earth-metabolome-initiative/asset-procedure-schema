# Time Report for APS Generation

The total time spent on all tasks was 7 minutes.
The slowest task was `Schema Validation` which took 6 minutes, 28 seconds, 449 ms, 848 µs and 944 ns (91.98% of all time).

| name                               | time                                             | percentage |
|------------------------------------|--------------------------------------------------|------------|
| Database Introspection             | 10 seconds, 993 ms, 174 µs and 42 ns             | 2.60%      |
| Schema Validation                  | 6 minutes, 28 seconds, 449 ms, 848 µs and 944 ns | 91.98%     |
| SQL Workspace Generation           | 21 seconds, 296 ms, 725 µs and 771 ns            | 5.04%      |
| TOML Formatting                    | 483 ms, 754 µs and 746 ns                        | 0.11%      |
| Code Formatting (1)                | 1 second, 38 ms, 146 µs and 341 ns               | 0.25%      |
| Workspace Dependency Visualization | 27 ms, 356 µs and 858 ns                         | 0.01%      |
| DAG Structure Visualization        | 17 ms, 885 µs and 712 ns                         | 0.00%      |

## Time Report for SQL Workspace Generation

The total time spent on all tasks was 21 seconds.
The slowest task was `writing_crate_lib` which took 18 seconds, 248 ms, 709 µs and 354 ns (85.69% of all time).

| name                                                       | time                                  | percentage |
|------------------------------------------------------------|---------------------------------------|------------|
| workspace_rustfmt                                          | 83 µs and 457 ns                      | 0.00%      |
| writing_enum_crate                                         | 356 ms, 338 µs and 173 ns             | 1.67%      |
| writing_crate_toml                                         | 722 ms, 632 µs and 393 ns             | 3.39%      |
| writing_crate_lib                                          | 18 seconds, 248 ms, 709 µs and 354 ns | 85.69%     |
| writing_sink_crate_toml                                    | 461 µs and 803 ns                     | 0.00%      |
| writing_sink_crate_lib                                     | 1 second, 98 ms, 723 µs and 693 ns    | 5.16%      |
| writing_sink_crate_toml_aps-dag-connetto_durable_instances | 87 µs and 886 ns                      | 0.00%      |
| writing_sink_crate_lib_aps-dag-connetto_durable_instances  | 27 ms, 603 µs and 454 ns              | 0.13%      |
| writing_sink_crate_toml_aps-dag-connetto_sync_events       | 58 µs and 20 ns                       | 0.00%      |
| writing_sink_crate_lib_aps-dag-connetto_sync_events        | 26 ms, 693 µs and 393 ns              | 0.13%      |
| writing_sink_crate_toml_aps-dag-grantees                   | 634 µs and 219 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-grantees                    | 44 ms, 291 µs and 794 ns              | 0.21%      |
| writing_sink_crate_toml_aps-dag-login_sessions             | 69 µs and 361 ns                      | 0.00%      |
| writing_sink_crate_lib_aps-dag-login_sessions              | 25 ms, 193 µs and 268 ns              | 0.12%      |
| writing_sink_crate_toml_aps-dag-resources                  | 502 µs and 570 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-resources                   | 41 ms, 982 µs and 437 ns              | 0.20%      |
| writing_sink_crate_toml_aps-dag-users                      | 219 µs and 525 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-users                       | 32 ms, 780 µs and 722 ns              | 0.15%      |
| writing_sink_crate_toml_aps-dag-value_declarations         | 268 µs and 437 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-value_declarations          | 33 ms, 806 µs and 170 ns              | 0.16%      |
| writing_sink_crate_toml_aps-dag-values                     | 215 µs and 57 ns                      | 0.00%      |
| writing_sink_crate_lib_aps-dag-values                      | 36 ms, 682 µs and 508 ns              | 0.17%      |
| workspace_toml                                             | 598 ms, 688 µs and 77 ns              | 2.81%      |
