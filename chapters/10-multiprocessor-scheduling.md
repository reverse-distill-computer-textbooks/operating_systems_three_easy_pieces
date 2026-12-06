# 10. Multiprocessor Scheduling

*Virtualization · OSTEP v1.00 (2018) · Independent study notes*

## 10.1 Background: Multiprocessor Architecture

Private caches reduce access latency; coherent shared memory coordinates copies of a cache line, but coherence traffic still costs cycles.

## 10.2 Don’t Forget Synchronization

Shared runnable queues need synchronization so two cores cannot select the same task. Correctness alone does not prevent queue contention.

## 10.3 One Final Issue: Cache Affinity

Keeping a task on its recent core can reuse hot cache state. Break affinity when keeping it would leave significant capacity unused.

## 10.4 Single-Queue Scheduling

One global queue naturally shares runnable work, but selecting from it can contend and migrate tasks.

## 10.5 Multi-Queue Scheduling

Per-core queues localize work; periodic balancing or work stealing handles uneven load without putting every dispatch on a global lock.

## 10.6 Linux Multiprocessor Schedulers

The edition illustrates several historical Linux schedulers. Keep their data structures separate from portable principles such as topology-aware balancing.

## 10.7 Summary

A good exam answer discusses load balance and affinity together, not as independent wins.

## Try it in Python and Rust

Use the [paired lab guide](../examples/README.md#cpu) and run the matching experiment in both languages. Predict the result before running the checks.

- [Python source](../examples/python/labs.py)
- [Rust source](../examples/rust/labs.rs)

[Book and edition](https://research.cs.wisc.edu/wind/OSTEP/) · [Official v1.00 contents](https://research.cs.wisc.edu/wind/OSTEP/toc.pdf)
