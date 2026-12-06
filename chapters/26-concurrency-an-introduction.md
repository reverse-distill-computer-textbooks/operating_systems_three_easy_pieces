# 26. Concurrency: An Introduction

*Concurrency · OSTEP v1.00 (2018) · Independent study notes*

## 26.1 Why Use Threads?

Threads share mappings and can use multiple cores or overlap blocking I/O, but a shared address space makes synchronization necessary.

## 26.2 An Example: Thread Creation

Starting a worker makes it independently schedulable. Creation order is not a portable execution order.

## 26.3 Why It Gets Worse: Shared Data

Most read-modify-write sequences consist of separate operations. Even sequentially consistent individual reads and writes do not make their combination indivisible.

## 26.4 The Heart Of The Problem: Uncontrolled Scheduling

If an execution can be preempted between load and store, enumerate both threads' legal next steps instead of assuming a preferred order.

## 26.5 The Wish For Atomicity

A critical section protects an invariant across multiple operations. Protect readers too when their observation must reflect one consistent state.

## 26.6 One More Problem: Waiting For Another

A mutex gives exclusion; a join or a condition wait gives ordering. Choose the wait based on the predicate you need.

## 26.7 Summary: Why in OS Class?

Use the concurrency lab to protect a counter, then explain why identical final outputs from unreliable unprotected tests would not prove correctness.

## Try it in Python and Rust

Use the [paired lab guide](../examples/README.md#threads) and run the matching experiment in both languages. Predict the result before running the checks.

- [Python source](../examples/python/labs.py)
- [Rust source](../examples/rust/labs.rs)

[Book and edition](https://research.cs.wisc.edu/wind/OSTEP/) · [Official v1.00 contents](https://research.cs.wisc.edu/wind/OSTEP/toc.pdf)
