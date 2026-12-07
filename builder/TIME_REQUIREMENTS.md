# Time Report for APS Generation

The total time spent on all tasks was 18 minutes.
The slowest task was `Schema Validation` which took 16 minutes, 9 seconds, 194 ms, 590 µs and 385 ns (87.42% of all time).

| name                               | time                                             | percentage |
|------------------------------------|--------------------------------------------------|------------|
| Database Introspection             | 4 seconds, 393 ms, 958 µs and 988 ns             | 0.40%      |
| Schema Validation                  | 16 minutes, 9 seconds, 194 ms, 590 µs and 385 ns | 87.42%     |
| SQL Workspace Generation           | 2 minutes, 11 seconds, 335 ms, 539 µs and 983 ns | 11.85%     |
| TOML Formatting                    | 51 ms, 820 µs and 228 ns                         | 0.00%      |
| Code Formatting (1)                | 54 ms, 827 µs and 168 ns                         | 0.00%      |
| Clippy Fixes                       | 44 ms, 662 µs and 234 ns                         | 0.00%      |
| Code Formatting (2)                | 51 ms, 15 µs and 668 ns                          | 0.00%      |
| Workspace Dependency Visualization | 1 second, 795 ms, 85 µs and 715 ns               | 0.16%      |
| DAG Structure Visualization        | 1 second, 801 ms, 364 µs and 50 ns               | 0.16%      |

## Time Report for SQL Workspace Generation

The total time spent on all tasks was 2 minutes.
The slowest task was `writing_crate_lib` which took 1 minute, 15 seconds, 367 ms, 971 µs and 931 ns (57.39% of all time).

| name                                      | time                                            | percentage |
|-------------------------------------------|-------------------------------------------------|------------|
| writing_enum_crate                        | 8 ms, 658 µs and 386 ns                         | 0.01%      |
| writing_crate_toml                        | 25 seconds, 163 ms, 659 µs and 761 ns           | 19.16%     |
| writing_crate_lib                         | 1 minute, 15 seconds, 367 ms, 971 µs and 931 ns | 57.39%     |
| writing_sink_crate_toml                   | 542 µs and 354 ns                               | 0.00%      |
| writing_sink_crate_lib                    | 6 seconds, 613 ms, 520 µs and 482 ns            | 5.04%      |
| writing_sink_crate_toml_aps-dag-grantees  | 458 µs and 246 ns                               | 0.00%      |
| writing_sink_crate_lib_aps-dag-grantees   | 2 ms, 582 µs and 369 ns                         | 0.00%      |
| writing_sink_crate_toml_aps-dag-resources | 282 µs and 454 ns                               | 0.00%      |
| writing_sink_crate_lib_aps-dag-resources  | 2 ms, 244 µs and 951 ns                         | 0.00%      |
| writing_sink_crate_toml_aps-dag-users     | 227 µs and 710 ns                               | 0.00%      |
| writing_sink_crate_lib_aps-dag-users      | 922 µs and 303 ns                               | 0.00%      |
| workspace_toml                            | 24 seconds, 174 ms, 299 µs and 35 ns            | 18.41%     |
| workspace_rustfmt                         | 170 µs and 1 ns                                 | 0.00%      |
