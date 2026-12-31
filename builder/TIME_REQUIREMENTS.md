# Time Report for APS Generation

The total time spent on all tasks was 6 minutes.
The slowest task was `Schema Validation` which took 6 minutes, 12 seconds, 690 ms, 757 µs and 779 ns (93.18% of all time).

| name                               | time                                             | percentage |
|------------------------------------|--------------------------------------------------|------------|
| Database Introspection             | 4 seconds, 554 ms, 487 µs and 234 ns             | 1.14%      |
| Schema Validation                  | 6 minutes, 12 seconds, 690 ms, 757 µs and 779 ns | 93.18%     |
| SQL Workspace Generation           | 21 seconds, 865 ms, 218 µs and 355 ns            | 5.47%      |
| TOML Formatting                    | 93 ms, 461 µs and 919 ns                         | 0.02%      |
| Code Formatting (1)                | 741 ms, 281 µs and 11 ns                         | 0.19%      |
| Workspace Dependency Visualization | 12 ms, 713 µs and 798 ns                         | 0.00%      |
| DAG Structure Visualization        | 8 ms, 788 µs and 416 ns                          | 0.00%      |

## Time Report for SQL Workspace Generation

The total time spent on all tasks was 21 seconds.
The slowest task was `writing_crate_lib` which took 19 seconds, 256 ms, 327 µs and 730 ns (88.07% of all time).

| name                                                       | time                                  | percentage |
|------------------------------------------------------------|---------------------------------------|------------|
| workspace_rustfmt                                          | 115 µs and 809 ns                     | 0.00%      |
| writing_enum_crate                                         | 374 ms, 856 µs and 37 ns              | 1.71%      |
| writing_crate_toml                                         | 809 ms, 109 µs and 646 ns             | 3.70%      |
| writing_crate_lib                                          | 19 seconds, 256 ms, 327 µs and 730 ns | 88.07%     |
| writing_sink_crate_toml                                    | 398 µs and 153 ns                     | 0.00%      |
| writing_sink_crate_lib                                     | 968 ms, 488 µs and 456 ns             | 4.43%      |
| writing_sink_crate_toml_aps-dag-connetto_durable_instances | 52 µs and 560 ns                      | 0.00%      |
| writing_sink_crate_lib_aps-dag-connetto_durable_instances  | 16 ms, 133 µs and 93 ns               | 0.07%      |
| writing_sink_crate_toml_aps-dag-connetto_sync_events       | 47 µs and 480 ns                      | 0.00%      |
| writing_sink_crate_lib_aps-dag-connetto_sync_events        | 16 ms, 975 µs and 496 ns              | 0.08%      |
| writing_sink_crate_toml_aps-dag-grantees                   | 343 µs and 951 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-grantees                    | 28 ms, 225 µs and 216 ns              | 0.13%      |
| writing_sink_crate_toml_aps-dag-login_sessions             | 52 µs and 59 ns                       | 0.00%      |
| writing_sink_crate_lib_aps-dag-login_sessions              | 16 ms, 661 µs and 282 ns              | 0.08%      |
| writing_sink_crate_toml_aps-dag-resources                  | 306 µs and 940 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-resources                   | 22 ms, 609 µs and 989 ns              | 0.10%      |
| writing_sink_crate_toml_aps-dag-users                      | 137 µs and 721 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-users                       | 20 ms, 485 µs and 71 ns               | 0.09%      |
| writing_sink_crate_toml_aps-dag-value_declarations         | 166 µs and 605 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-value_declarations          | 20 ms, 397 µs and 416 ns              | 0.09%      |
| writing_sink_crate_toml_aps-dag-values                     | 184 µs and 650 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-values                      | 20 ms, 802 µs and 91 ns               | 0.10%      |
| workspace_toml                                             | 292 ms, 340 µs and 904 ns             | 1.34%      |
