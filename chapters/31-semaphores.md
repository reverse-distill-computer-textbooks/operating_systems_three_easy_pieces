# 31. Semaphores

*Concurrency · OSTEP v1.00 (2018) · Independent study notes*

## 31.1 Semaphores: A Definition

A counting semaphore manages permits. Wait consumes one if available, otherwise blocks; post replenishes and may release a waiter.

## 31.2 Binary Semaphores (Locks)

One initial permit gives mutual exclusion if pairing is correct, but semaphores need not enforce mutex ownership.

## 31.3 Semaphores For Ordering

Zero initial permits can order two phases: wait in the consumer and signal after producer completion.

## 31.4 The Producer/Consumer (Bounded Buffer) Problem

Use empty slots and filled items as separate semaphore counts, and protect structure changes with a mutex. Acquiring the mutex before a potentially blocking permit can deadlock.

## 31.5 Reader-Writer Locks

Multiple readers may run together, but a writer needs exclusivity. A policy must decide how to handle sustained readers or sustained writers without starvation.

## 31.6 The Dining Philosophers

If every participant holds one fork and waits for the next, progress stops. A total lock order prevents a circular wait.

## 31.7 How To Implement Semaphores

A semaphore can be modeled with a mutex, count, condition and while loop. Increment and signal under a synchronization discipline consistent with the predicate.

## 31.8 Summary

State each semaphore's units. Counting items, free slots and participants are not interchangeable.

## Try it in Python and Rust

Use the [paired lab guide](../examples/README.md#queue) and run the matching experiment in both languages. Predict the result before running the checks.

- [Python source](../examples/python/labs.py)
- [Rust source](../examples/rust/labs.rs)

[Book and edition](https://research.cs.wisc.edu/wind/OSTEP/) · [Official v1.00 contents](https://research.cs.wisc.edu/wind/OSTEP/toc.pdf)
