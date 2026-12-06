# 8. Scheduling: The Multi-Level Feedback Queue

*Virtualization · OSTEP v1.00 (2018) · Independent study notes*

## 8.1 MLFQ: Basic Rules

Higher priority queues run first; round robin is a possible policy among equal priorities. Jobs begin high when little is known about them.

## 8.2 Attempt #1: How To Change Priority

Moving CPU-heavy jobs down gives short bursts faster service. But resetting history whenever a task yields confuses short individual bursts with low cumulative demand.

## 8.3 Attempt #2: The Priority Boost

A periodic boost bounds starvation under ordinary conditions and lets changed workloads be reclassified. A boost is an opportunity, not a throughput guarantee.

## 8.4 Attempt #3: Better Accounting

Charge total priority-level allotment even across yields; otherwise a task near its quantum boundary can preserve priority despite using most of the core.

## 8.5 Tuning MLFQ And Other Issues

Tune queue quanta and boost periods to expected latency and workload mix. No single settings fit both very short interactive tasks and long batch jobs.

## 8.6 MLFQ: Summary

For an exam trace, keep the priority, remaining allotment, queue position, and next boost as separate fields.

## Try it in Python and Rust

Use the [paired lab guide](../examples/README.md#cpu) and run the matching experiment in both languages. Predict the result before running the checks.

- [Python source](../examples/python/labs.py)
- [Rust source](../examples/rust/labs.rs)

[Book and edition](https://research.cs.wisc.edu/wind/OSTEP/) · [Official v1.00 contents](https://research.cs.wisc.edu/wind/OSTEP/toc.pdf)
