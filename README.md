# forst-control

Rust implementation of the first scoring software.

## Input format

Read scoring events from `stdin` using:

```text
<participant> <score_delta>
```

The app aggregates score deltas by participant and prints the final scoreboard sorted by score (descending) and participant name (ascending).