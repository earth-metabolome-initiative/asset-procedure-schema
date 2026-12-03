# Time Report for APS Generation

The total time spent on all tasks was 18 minutes.
The slowest task was `Schema Validation` which took 12 minutes, 53 seconds, 378 ms, 646 µs and 921 ns (70.66% of all time).

| name                               | time                                              | percentage |
|------------------------------------|---------------------------------------------------|------------|
| Database Introspection             | 2 seconds, 20 ms, 460 µs and 442 ns               | 0.18%      |
| Schema Validation                  | 12 minutes, 53 seconds, 378 ms, 646 µs and 921 ns | 70.66%     |
| SQL Workspace Generation           | 2 minutes, 11 seconds, 307 ms, 679 µs and 423 ns  | 12.00%     |
| TOML Formatting                    | 572 ms, 824 µs and 637 ns                         | 0.05%      |
| Code Formatting (1)                | 832 ms, 596 µs and 653 ns                         | 0.08%      |
| Clippy Fixes                       | 3 minutes, 4 seconds, 66 ms, 722 µs and 772 ns    | 16.82%     |
| Code Formatting (2)                | 459 ms, 298 µs and 551 ns                         | 0.04%      |
| Workspace Dependency Visualization | 948 ms, 3 µs and 535 ns                           | 0.09%      |
| DAG Structure Visualization        | 960 ms, 354 µs and 613 ns                         | 0.09%      |

## Time Report for SQL Workspace Generation

The total time spent on all tasks was 2 minutes.
The slowest task was `writing_crate_lib` which took 1 minute, 15 seconds, 655 ms and 302 ns (57.62% of all time).

| name                                      | time                                    | percentage |
|-------------------------------------------|-----------------------------------------|------------|
| writing_enum_crate                        | 17 ms, 90 µs and 972 ns                 | 0.01%      |
| writing_crate_toml                        | 28 seconds, 62 ms, 384 µs and 850 ns    | 21.37%     |
| writing_crate_lib                         | 1 minute, 15 seconds, 655 ms and 302 ns | 57.62%     |
| writing_sink_crate_toml                   | 570 µs and 860 ns                       | 0.00%      |
| writing_sink_crate_lib                    | 6 seconds, 728 ms, 467 µs and 939 ns    | 5.12%      |
| writing_sink_crate_toml_aps-dag-grantees  | 1 ms, 119 µs and 227 ns                 | 0.00%      |
| writing_sink_crate_lib_aps-dag-grantees   | 5 ms, 240 µs and 721 ns                 | 0.00%      |
| writing_sink_crate_toml_aps-dag-resources | 1 ms, 29 µs and 597 ns                  | 0.00%      |
| writing_sink_crate_lib_aps-dag-resources  | 4 ms, 822 µs and 931 ns                 | 0.00%      |
| writing_sink_crate_toml_aps-dag-users     | 1 ms, 27 µs and 954 ns                  | 0.00%      |
| writing_sink_crate_lib_aps-dag-users      | 5 ms, 101 µs and 187 ns                 | 0.00%      |
| workspace_toml                            | 20 seconds, 825 ms, 591 µs and 846 ns   | 15.86%     |
| workspace_rustfmt                         | 231 µs and 37 ns                        | 0.00%      |
