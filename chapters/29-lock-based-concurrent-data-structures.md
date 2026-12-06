# 29. Lock-based Concurrent Data Structures

*Concurrency · OSTEP v1.00 (2018) · Independent study notes*

## 29.1 Concurrent Counters

One lock makes a counter exact, but many cores writing one location contend. Sharded counts reduce hot writes and make aggregation potentially more expensive.

## 29.2 Concurrent Linked Lists

One list lock is easy to reason about; hand-over-hand locking can help some workloads at higher synchronization cost, and safe reclamation still matters.

## 29.3 Concurrent Queues

A bounded queue needs both a structural invariant and a policy for empty or full conditions; data integrity and progress are different checks.

## 29.4 Concurrent Hash Table

Separate bucket locks permit independent keys to proceed concurrently. A resize changes global structure and needs its own coordination plan.

## 29.5 Summary

Benchmark contention level and workload skew, not just thread count; a hot bucket can erase the benefit of many locks.

## Try it in Python and Rust

Use the [paired lab guide](../examples/README.md#threads) and run the matching experiment in both languages. Predict the result before running the checks.

- [Python source](../examples/python/labs.py)
- [Rust source](../examples/rust/labs.rs)

[Book and edition](https://research.cs.wisc.edu/wind/OSTEP/) · [Official v1.00 contents](https://research.cs.wisc.edu/wind/OSTEP/toc.pdf)
