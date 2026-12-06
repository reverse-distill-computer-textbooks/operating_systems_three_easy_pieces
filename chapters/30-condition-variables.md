# 30. Condition Variables

*Concurrency · OSTEP v1.00 (2018) · Independent study notes*

## 30.1 Definition and Routines

The mutex protects the predicate. Wait atomically releases it and sleeps, then reacquires before returning. Recheck in a while loop.

## 30.2 The Producer/Consumer (Bounded Buffer) Problem

Queue insertion makes not-empty possible; removal makes not-full possible. Separate conditions let a wake target a relevant role.

## 30.3 Covering Conditions

If waiters need different amounts of a resource, waking only one arbitrary waiter may wake someone unable to proceed. Broadcast plus predicate checks trades overhead for progress.

## 30.4 Summary

The condition variable is not an event history. The state, not the notification, answers whether work may proceed.

## Try it in Python and Rust

Use the [paired lab guide](../examples/README.md#queue) and run the matching experiment in both languages. Predict the result before running the checks.

- [Python source](../examples/python/labs.py)
- [Rust source](../examples/rust/labs.rs)

[Book and edition](https://research.cs.wisc.edu/wind/OSTEP/) · [Official v1.00 contents](https://research.cs.wisc.edu/wind/OSTEP/toc.pdf)
