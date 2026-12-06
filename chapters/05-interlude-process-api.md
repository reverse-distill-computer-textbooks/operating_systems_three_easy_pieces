# 5. Interlude: Process API

*Virtualization · OSTEP v1.00 (2018) · Independent study notes*

## 5.1 The fork() System Call

On POSIX, one successful fork gives one return in each of two processes. A private memory change after the fork is not a change to the other process's address space.

## 5.2 The wait() System Call

A parent waits for a child and receives status. Waiting is an ordering primitive for child completion, not a promise about which one ran first.

## 5.3 Finally, The exec() System Call

An exec family call replaces the process image on success without creating a new process identity. Success does not return to the old instruction stream.

## 5.4 Why? Motivating The API

Separating clone from replacement lets a shell adjust descriptors between them. High-level subprocess APIs package common flows without exposing every low-level detail.

## 5.5 Process Control And Users

Permission checks restrict who may signal or manage a process. Distinguish asking a process to stop cooperatively from forcefully terminating it.

## 5.6 Useful Tools

Start diagnosis with process state, elapsed time, and CPU time; a large elapsed time with little CPU time suggests waiting rather than computation.

## 5.7 Summary

Subprocess tests should check bytes, exit status and timeouts, not a guessed order between independent processes.

## Try it in Python and Rust

Use the [paired lab guide](../examples/README.md#process) and run the matching experiment in both languages. Predict the result before running the checks.

- [Python source](../examples/python/labs.py)
- [Rust source](../examples/rust/labs.rs)

[Book and edition](https://research.cs.wisc.edu/wind/OSTEP/) · [Official v1.00 contents](https://research.cs.wisc.edu/wind/OSTEP/toc.pdf)
