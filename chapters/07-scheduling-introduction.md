# 7. Scheduling: Introduction

*Virtualization · OSTEP v1.00 (2018) · Independent study notes*

## 7.1 Workload Assumptions

Simplify to known service times and a single core first, then add arrival differences and I/O to reveal which conclusions required the earlier assumptions.

## 7.2 Scheduling Metrics

Turnaround is completion minus arrival; response is first service minus arrival. A metric about first service says nothing by itself about completion.

## 7.3 First In, First Out (FIFO)

FIFO is simple and predictable but can strand short jobs behind a long one. With all arriving together, durations 8, 2, 1 yield completion times 8, 10, 11.

## 7.4 Shortest Job First (SJF)

SJF runs 1, 2, 8 for those same jobs; completion times 1, 3, 11 lower the mean without shortening the last completion.

## 7.5 Shortest Time-to-Completion First (STCF)

When jobs can arrive later and preemption is cheap, shortest remaining time can interrupt a longer job. A late short job no longer has to wait for the whole earlier burst.

## 7.6 A New Metric: Response Time

A system can lower time to first CPU by sharing it early even if that worsens mean turnaround. State the workload's objective before judging the policy.

## 7.7 Round Robin

Round robin rotates ready jobs after a bounded quantum. Smaller quanta reduce waiting between turns but make switch overhead a larger fraction of work.

## 7.8 Incorporating I/O

When a job blocks for I/O, schedule a different ready job. CPU service and device service can overlap even though CPU execution on one core cannot.

## 7.9 No More Oracle

Real service times are unknown. Estimate behavior from prior bursts rather than treating textbook clairvoyant policies as implementable baselines.

## 7.10 Summary

Run the CPU scheduling lab and explain why FIFO and RR need not agree on which job has the least response time after a longer job starts.

## Try it in Python and Rust

Use the [paired lab guide](../examples/README.md#cpu) and run the matching experiment in both languages. Predict the result before running the checks.

- [Python source](../examples/python/labs.py)
- [Rust source](../examples/rust/labs.rs)

[Book and edition](https://research.cs.wisc.edu/wind/OSTEP/) · [Official v1.00 contents](https://research.cs.wisc.edu/wind/OSTEP/toc.pdf)
