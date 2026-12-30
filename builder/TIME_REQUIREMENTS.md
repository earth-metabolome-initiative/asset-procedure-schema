# Time Report for APS Generation

The total time spent on all tasks was 5 minutes.
The slowest task was `Schema Validation` which took 5 minutes, 15 seconds, 900 ms, 639 µs and 124 ns (90.54% of all time).

| name                               | time                                             | percentage |
|------------------------------------|--------------------------------------------------|------------|
| Database Introspection             | 4 seconds, 733 ms, 651 µs and 343 ns             | 1.36%      |
| Schema Validation                  | 5 minutes, 15 seconds, 900 ms, 639 µs and 124 ns | 90.54%     |
| SQL Workspace Generation           | 19 seconds, 192 ms, 404 µs and 264 ns            | 5.50%      |
| TOML Formatting                    | 287 ms, 447 µs and 289 ns                        | 0.08%      |
| Code Formatting (1)                | 757 ms, 670 µs and 928 ns                        | 0.22%      |
| Clippy Fixes                       | 7 seconds, 258 ms, 520 µs and 19 ns              | 2.08%      |
| Code Formatting (2)                | 758 ms, 916 µs and 172 ns                        | 0.22%      |
| Workspace Dependency Visualization | 11 ms, 908 µs and 731 ns                         | 0.00%      |
| DAG Structure Visualization        | 9 ms, 193 µs and 631 ns                          | 0.00%      |

## Time Report for SQL Workspace Generation

The total time spent on all tasks was 19 seconds.
The slowest task was `writing_crate_lib` which took 16 seconds, 760 ms, 604 µs and 952 ns (87.33% of all time).

| name                                                       | time                                  | percentage |
|------------------------------------------------------------|---------------------------------------|------------|
| workspace_rustfmt                                          | 63 µs and 190 ns                      | 0.00%      |
| writing_enum_crate                                         | 357 ms, 826 µs and 117 ns             | 1.86%      |
| writing_crate_toml                                         | 586 ms, 450 µs and 812 ns             | 3.06%      |
| writing_crate_lib                                          | 16 seconds, 760 ms, 604 µs and 952 ns | 87.33%     |
| writing_sink_crate_toml                                    | 370 µs and 500 ns                     | 0.00%      |
| writing_sink_crate_lib                                     | 1 second, 9 ms, 82 µs and 841 ns      | 5.26%      |
| writing_sink_crate_toml_aps-dag-connetto_durable_instances | 47 µs and 329 ns                      | 0.00%      |
| writing_sink_crate_lib_aps-dag-connetto_durable_instances  | 18 ms, 423 µs and 59 ns               | 0.10%      |
| writing_sink_crate_toml_aps-dag-connetto_sync_events       | 38 µs and 873 ns                      | 0.00%      |
| writing_sink_crate_lib_aps-dag-connetto_sync_events        | 17 ms, 98 µs and 327 ns               | 0.09%      |
| writing_sink_crate_toml_aps-dag-grantees                   | 254 µs and 10 ns                      | 0.00%      |
| writing_sink_crate_lib_aps-dag-grantees                    | 26 ms, 252 µs and 704 ns              | 0.14%      |
| writing_sink_crate_toml_aps-dag-login_sessions             | 37 µs and 671 ns                      | 0.00%      |
| writing_sink_crate_lib_aps-dag-login_sessions              | 17 ms, 510 µs and 816 ns              | 0.09%      |
| writing_sink_crate_toml_aps-dag-resources                  | 226 µs and 388 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-resources                   | 22 ms, 543 µs and 986 ns              | 0.12%      |
| writing_sink_crate_toml_aps-dag-users                      | 84 µs and 209 ns                      | 0.00%      |
| writing_sink_crate_lib_aps-dag-users                       | 15 ms, 989 µs and 721 ns              | 0.08%      |
| writing_sink_crate_toml_aps-dag-value_declarations         | 108 µs and 205 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-value_declarations          | 19 ms, 33 µs and 353 ns               | 0.10%      |
| writing_sink_crate_toml_aps-dag-values                     | 70 µs and 33 ns                       | 0.00%      |
| writing_sink_crate_lib_aps-dag-values                      | 18 ms, 353 µs and 959 ns              | 0.10%      |
| workspace_toml                                             | 321 ms, 933 µs and 209 ns             | 1.68%      |
