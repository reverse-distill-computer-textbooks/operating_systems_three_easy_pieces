# 27. Interlude: Thread API

*Concurrency · OSTEP v1.00 (2018) · Independent study notes*

## 27.1 Thread Creation

Move or share arguments with lifetimes that outlast work. In Rust, owned values, scoped threads, and Arc give different lifetime options.

## 27.2 Thread Completion

Join waits for termination and exposes success or failure. Releasing a thread handle is not generally the same as joining.

## 27.3 Locks

Acquire a lock before observing or modifying protected state. Scoped guards prevent missed unlocks on ordinary early returns.

## 27.4 Condition Variables

Wait with the mutex and a predicate loop; a signal alone does not promise the condition remains true.

## 27.5 Compiling and Running

Compiler flags vary for low-level pthreads; these companion examples use only standard Python and Rust and need no third-party dependencies.

## 27.6 Summary

Choose creation, join, mutex, and condition APIs by the invariant each one protects, not their similar function signatures.

## Try it in Python and Rust

Use the [paired lab guide](../examples/README.md#threads) and run the matching experiment in both languages. Predict the result before running the checks.

- [Python source](../examples/python/labs.py)
- [Rust source](../examples/rust/labs.rs)

[Book and edition](https://research.cs.wisc.edu/wind/OSTEP/) · [Official v1.00 contents](https://research.cs.wisc.edu/wind/OSTEP/toc.pdf)
