# Time Report for APS Generation

The total time spent on all tasks was 5 minutes.
The slowest task was `Schema Validation` which took 4 minutes, 43 seconds, 721 ms, 525 µs and 51 ns (87.81% of all time).

| name                               | time                                            | percentage |
|------------------------------------|-------------------------------------------------|------------|
| Database Introspection             | 4 seconds, 863 ms, 999 µs and 158 ns            | 1.51%      |
| Schema Validation                  | 4 minutes, 43 seconds, 721 ms, 525 µs and 51 ns | 87.81%     |
| SQL Workspace Generation           | 24 seconds, 271 ms, 215 µs and 672 ns           | 7.51%      |
| TOML Formatting                    | 229 ms, 94 µs and 217 ns                        | 0.07%      |
| Code Formatting (1)                | 908 ms, 565 µs and 628 ns                       | 0.28%      |
| Clippy Fixes                       | 8 seconds, 205 ms, 262 µs and 50 ns             | 2.54%      |
| Code Formatting (2)                | 890 ms, 117 µs and 543 ns                       | 0.28%      |
| Workspace Dependency Visualization | 16 ms, 792 µs and 28 ns                         | 0.01%      |
| DAG Structure Visualization        | 11 ms, 602 µs and 793 ns                        | 0.00%      |

## Time Report for SQL Workspace Generation

The total time spent on all tasks was 24 seconds.
The slowest task was `writing_crate_lib` which took 21 seconds, 264 ms, 117 µs and 521 ns (87.61% of all time).

| name                                                       | time                                  | percentage |
|------------------------------------------------------------|---------------------------------------|------------|
| workspace_rustfmt                                          | 91 µs and 242 ns                      | 0.00%      |
| writing_enum_crate                                         | 745 ms, 970 µs and 920 ns             | 3.07%      |
| writing_crate_toml                                         | 663 ms, 677 µs and 109 ns             | 2.73%      |
| writing_crate_lib                                          | 21 seconds, 264 ms, 117 µs and 521 ns | 87.61%     |
| writing_sink_crate_toml                                    | 378 µs and 165 ns                     | 0.00%      |
| writing_sink_crate_lib                                     | 1 second, 193 ms, 294 µs and 104 ns   | 4.92%      |
| writing_sink_crate_toml_aps-dag-connetto_durable_instances | 50 µs and 425 ns                      | 0.00%      |
| writing_sink_crate_lib_aps-dag-connetto_durable_instances  | 20 ms, 799 µs and 800 ns              | 0.09%      |
| writing_sink_crate_toml_aps-dag-connetto_sync_events       | 52 µs and 679 ns                      | 0.00%      |
| writing_sink_crate_lib_aps-dag-connetto_sync_events        | 19 ms, 880 µs and 483 ns              | 0.08%      |
| writing_sink_crate_toml_aps-dag-grantees                   | 349 µs and 320 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-grantees                    | 29 ms, 117 µs and 516 ns              | 0.12%      |
| writing_sink_crate_toml_aps-dag-login_sessions             | 29 µs and 786 ns                      | 0.00%      |
| writing_sink_crate_lib_aps-dag-login_sessions              | 21 ms, 733 µs and 916 ns              | 0.09%      |
| writing_sink_crate_toml_aps-dag-resources                  | 314 µs and 384 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-resources                   | 25 ms, 998 µs and 554 ns              | 0.11%      |
| writing_sink_crate_toml_aps-dag-users                      | 87 µs and 74 ns                       | 0.00%      |
| writing_sink_crate_lib_aps-dag-users                       | 21 ms, 771 µs and 256 ns              | 0.09%      |
| writing_sink_crate_toml_aps-dag-value_declarations         | 136 µs and 77 ns                      | 0.00%      |
| writing_sink_crate_lib_aps-dag-value_declarations          | 22 ms, 654 µs and 175 ns              | 0.09%      |
| writing_sink_crate_toml_aps-dag-values                     | 93 µs and 376 ns                      | 0.00%      |
| writing_sink_crate_lib_aps-dag-values                      | 24 ms, 130 µs and 504 ns              | 0.10%      |
| workspace_toml                                             | 216 ms, 487 µs and 286 ns             | 0.89%      |
