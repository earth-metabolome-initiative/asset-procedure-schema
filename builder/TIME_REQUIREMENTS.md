# Time Report for APS Generation

The total time spent on all tasks was 21 minutes.
The slowest task was `Schema Validation` which took 12 minutes, 10 seconds, 646 ms, 717 µs and 273 ns (55.75% of all time).

| name                               | time                                              | percentage |
|------------------------------------|---------------------------------------------------|------------|
| Database Introspection             | 4 seconds, 156 ms, 85 µs and 755 ns               | 0.32%      |
| Schema Validation                  | 12 minutes, 10 seconds, 646 ms, 717 µs and 273 ns | 55.75%     |
| SQL Workspace Generation           | 1 minute, 43 seconds, 855 ms, 814 µs and 62 ns    | 7.92%      |
| TOML Formatting                    | 67 ms, 670 µs and 704 ns                          | 0.01%      |
| Code Formatting (1)                | 1 second, 113 ms, 821 µs and 523 ns               | 0.08%      |
| Clippy Fixes                       | 7 minutes, 48 seconds, 374 ms, 193 µs and 642 ns  | 35.74%     |
| Code Formatting (2)                | 464 ms, 184 µs and 775 ns                         | 0.04%      |
| Workspace Dependency Visualization | 943 ms, 173 µs and 151 ns                         | 0.07%      |
| DAG Structure Visualization        | 968 ms, 60 µs and 227 ns                          | 0.07%      |

## Time Report for SQL Workspace Generation

The total time spent on all tasks was 2 minutes.
The slowest task was `writing_crate_lib` which took 52 seconds, 875 ms, 571 µs and 554 ns (50.91% of all time).

| name                                      | time                                  | percentage |
|-------------------------------------------|---------------------------------------|------------|
| writing_enum_crate                        | 30 ms, 354 µs and 729 ns              | 0.03%      |
| writing_crate_toml                        | 20 seconds, 510 ms, 58 µs and 140 ns  | 19.75%     |
| writing_crate_lib                         | 52 seconds, 875 ms, 571 µs and 554 ns | 50.91%     |
| writing_sink_crate_toml                   | 474 µs and 746 ns                     | 0.00%      |
| writing_sink_crate_lib                    | 4 seconds, 14 ms, 837 µs and 785 ns   | 3.87%      |
| writing_sink_crate_toml_aps-dag-grantees  | 1 ms, 97 µs and 601 ns                | 0.00%      |
| writing_sink_crate_lib_aps-dag-grantees   | 6 ms, 338 µs and 27 ns                | 0.01%      |
| writing_sink_crate_toml_aps-dag-resources | 826 µs and 950 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-resources  | 6 ms, 116 µs and 780 ns               | 0.01%      |
| writing_sink_crate_toml_aps-dag-users     | 770 µs and 143 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-users      | 7 ms, 832 µs and 877 ns               | 0.01%      |
| workspace_toml                            | 26 seconds, 401 ms, 92 µs and 105 ns  | 25.42%     |
| workspace_rustfmt                         | 442 µs and 625 ns                     | 0.00%      |
