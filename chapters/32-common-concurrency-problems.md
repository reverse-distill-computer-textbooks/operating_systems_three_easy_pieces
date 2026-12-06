# 32. Common Concurrency Problems

*Concurrency · OSTEP v1.00 (2018) · Independent study notes*

## 32.1 What Types Of Bugs Exist?

Separate incorrect orderings, atomicity violations, and deadlocks. A program can compute a wrong answer without any thread hanging.

## 32.2 Non-Deadlock Bugs

An ordering bug assumes one event happened before another without imposing that constraint. Atomicity bugs expose intermediate state intended to be indivisible.

## 32.3 Deadlock Bugs

Mutual exclusion, hold-and-wait, no preemption and circular wait are the classic deadlock conditions. Enforce one lock order to rule out cycles when resources fit that model.

## 32.4 Summary

Do not fix an ordering bug with a guessed sleep. Use a real synchronization relation and test the adverse schedule.

## Try it in Python and Rust

Use the [paired lab guide](../examples/README.md#threads) and run the matching experiment in both languages. Predict the result before running the checks.

- [Python source](../examples/python/labs.py)
- [Rust source](../examples/rust/labs.rs)

[Book and edition](https://research.cs.wisc.edu/wind/OSTEP/) · [Official v1.00 contents](https://research.cs.wisc.edu/wind/OSTEP/toc.pdf)
