# Time Report for APS Generation

The total time spent on all tasks was 19 minutes.
The slowest task was `Schema Validation` which took 17 minutes, 17 seconds, 322 ms, 394 µs and 631 ns (89.13% of all time).

| name                               | time                                              | percentage |
|------------------------------------|---------------------------------------------------|------------|
| Database Introspection             | 1 second, 81 ms, 526 µs and 731 ns                | 0.09%      |
| Schema Validation                  | 17 minutes, 17 seconds, 322 ms, 394 µs and 631 ns | 89.13%     |
| SQL Workspace Generation           | 1 minute, 8 seconds, 353 ms, 748 µs and 320 ns    | 5.87%      |
| TOML Formatting                    | 506 ms, 933 µs and 860 ns                         | 0.04%      |
| Code Formatting (1)                | 840 ms, 625 µs and 729 ns                         | 0.07%      |
| Clippy Fixes                       | 51 seconds, 458 ms, 295 µs and 528 ns             | 4.42%      |
| Code Formatting (2)                | 535 ms, 974 µs and 94 ns                          | 0.05%      |
| Workspace Dependency Visualization | 1 second, 770 ms, 156 µs and 742 ns               | 0.15%      |
| DAG Structure Visualization        | 1 second, 944 ms, 499 µs and 806 ns               | 0.17%      |

## Time Report for SQL Workspace Generation

The total time spent on all tasks was a minute.
The slowest task was `writing_crate_lib` which took 38 seconds, 260 ms, 9 µs and 700 ns (55.97% of all time).

| name                                               | time                                  | percentage |
|----------------------------------------------------|---------------------------------------|------------|
| writing_enum_crate                                 | 19 ms, 825 µs and 520 ns              | 0.03%      |
| writing_crate_toml                                 | 13 seconds, 788 ms, 484 µs and 995 ns | 20.17%     |
| writing_crate_lib                                  | 38 seconds, 260 ms, 9 µs and 700 ns   | 55.97%     |
| writing_sink_crate_toml                            | 1 ms, 169 µs and 732 ns               | 0.00%      |
| writing_sink_crate_lib                             | 3 seconds, 625 ms, 648 µs and 565 ns  | 5.30%      |
| writing_sink_crate_toml_aps-dag-grantees           | 633 µs and 318 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-grantees            | 3 ms, 95 µs and 365 ns                | 0.00%      |
| writing_sink_crate_toml_aps-dag-login_sessions     | 313 µs and 12 ns                      | 0.00%      |
| writing_sink_crate_lib_aps-dag-login_sessions      | 266 µs and 314 ns                     | 0.00%      |
| writing_sink_crate_toml_aps-dag-resources          | 425 µs and 855 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-resources           | 2 ms, 761 µs and 62 ns                | 0.00%      |
| writing_sink_crate_toml_aps-dag-users              | 435 µs and 624 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-users               | 1 ms, 541 µs and 165 ns               | 0.00%      |
| writing_sink_crate_toml_aps-dag-value_declarations | 369 µs and 458 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-value_declarations  | 369 µs and 890 ns                     | 0.00%      |
| workspace_toml                                     | 12 seconds, 648 ms, 37 µs and 792 ns  | 18.50%     |
| workspace_rustfmt                                  | 360 µs and 953 ns                     | 0.00%      |
