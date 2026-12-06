# 33. Event-based Concurrency

*Concurrency · OSTEP v1.00 (2018) · Independent study notes*

## 33.1 The Basic Idea: An Event Loop

One loop dispatches callbacks when events become ready. Make each callback bounded so the loop can revisit other work promptly.

## 33.2 An Important API: select() (or poll())

Readiness multiplexers tell you which handles can make progress; readiness is not a promise all application bytes are ready.

## 33.3 Using select()

On a readable handle, consume bounded data and maintain partial-message state. Portable high-level selectors can avoid exposing a specific polling API.

## 33.4 Why Simpler? No Locks Needed

Single-threaded ownership can avoid locks for loop state, but external worker threads and shared services still need a coordination boundary.

## 33.5 A Problem: Blocking System Calls

A blocking read or CPU-heavy callback can stall unrelated clients. Measure queueing delays, not only task throughput.

## 33.6 A Solution: Asynchronous I/O

Asynchronous I/O separates submission and completion. Offload blocking work when the platform or library lacks a suitable async operation.

## 33.7 Another Problem: State Management

Callbacks cross time gaps, so preserve state explicitly or via coroutine suspension. Cancellation and cleanup must propagate.

## 33.8 What Is Still Difficult With Events

Parallel CPU work, signals, shared state and backpressure remain difficult. Event loops are not a universal substitute for threads.

## 33.9 Summary

Use events for many mostly idle I/O operations; consider a worker pool when substantial CPU computation dominates.

## Try it in Python and Rust

Use the [paired lab guide](../examples/README.md#events) and run the matching experiment in both languages. Predict the result before running the checks.

- [Python source](../examples/python/labs.py)
- [Rust source](../examples/rust/labs.rs)

[Book and edition](https://research.cs.wisc.edu/wind/OSTEP/) · [Official v1.00 contents](https://research.cs.wisc.edu/wind/OSTEP/toc.pdf)
