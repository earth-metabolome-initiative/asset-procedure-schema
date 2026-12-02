# Time Report for APS Generation

The total time spent on all tasks was 10 minutes.
The slowest task was `Schema Validation` which took 8 minutes, 59 seconds, 576 ms, 444 µs and 957 ns (82.39% of all time).

| name                               | time                                             | percentage |
|------------------------------------|--------------------------------------------------|------------|
| Database Introspection             | 2 seconds, 742 ms, 484 µs and 799 ns             | 0.42%      |
| Schema Validation                  | 8 minutes, 59 seconds, 576 ms, 444 µs and 957 ns | 82.39%     |
| SQL Workspace Generation           | 1 minute, 12 seconds, 916 ms, 208 µs and 18 ns   | 11.13%     |
| TOML Formatting                    | 555 ms, 322 µs and 47 ns                         | 0.08%      |
| Code Formatting (1)                | 861 ms, 761 µs and 401 ns                        | 0.13%      |
| Clippy Fixes                       | 35 seconds, 933 ms, 337 µs and 492 ns            | 5.49%      |
| Code Formatting (2)                | 490 ms, 842 µs and 685 ns                        | 0.07%      |
| Workspace Dependency Visualization | 913 ms, 745 µs and 29 ns                         | 0.14%      |
| DAG Structure Visualization        | 933 ms, 759 µs and 470 ns                        | 0.14%      |

## Time Report for SQL Workspace Generation

The total time spent on all tasks was a minute.
The slowest task was `writing_crate_lib` which took 40 seconds, 642 ms, 848 µs and 383 ns (55.74% of all time).

| name                                      | time                                  | percentage |
|-------------------------------------------|---------------------------------------|------------|
| writing_enum_crate                        | 3 ms, 618 µs and 491 ns               | 0.00%      |
| writing_crate_toml                        | 14 seconds, 799 ms, 859 µs and 498 ns | 20.30%     |
| writing_crate_lib                         | 40 seconds, 642 ms, 848 µs and 383 ns | 55.74%     |
| writing_sink_crate_toml                   | 370 µs and 280 ns                     | 0.00%      |
| writing_sink_crate_lib                    | 3 seconds, 881 ms, 335 µs and 684 ns  | 5.32%      |
| writing_sink_crate_toml_aps-dag-grantees  | 451 µs and 473 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-grantees   | 2 ms, 100 µs and 580 ns               | 0.00%      |
| writing_sink_crate_toml_aps-dag-resources | 260 µs and 393 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-resources  | 1 ms, 560 µs and 940 ns               | 0.00%      |
| writing_sink_crate_toml_aps-dag-users     | 245 µs and 645 ns                     | 0.00%      |
| writing_sink_crate_lib_aps-dag-users      | 1 ms, 604 µs and 553 ns               | 0.00%      |
| workspace_toml                            | 13 seconds, 581 ms, 782 µs and 929 ns | 18.63%     |
| workspace_rustfmt                         | 169 µs and 169 ns                     | 0.00%      |
