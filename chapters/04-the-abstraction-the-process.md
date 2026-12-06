# 4. The Abstraction: The Process

*Virtualization · OSTEP v1.00 (2018) · Independent study notes*

## 4.1 The Abstraction: A Process

A program is stored code; a process adds registers, mappings, open resources, and execution state. Two invocations of the same binary are independent by default.

## 4.2 Process API

Process interfaces cover create, terminate, wait, inspect, and control. Parent wait is distinct from the child exiting: it collects the result and frees bookkeeping.

## 4.3 Process Creation: A Little More Detail

Creation establishes a starting address space and execution context, with loader and OS details determining argument placement and mapped segments. Demand paging means mapping is not the same as immediately reading every byte.

## 4.4 Process States

In the basic model a runnable process waits for CPU, a running process has CPU, and a blocked process awaits an event. A completed I/O makes a process runnable, not necessarily running.

## 4.5 Data Structures

A process control block records metadata needed when execution is suspended. Compare the saved program counter and registers with the runnable queue: one is context, the other policy state.

## 4.6 Summary

Translate any schedule trace into a sequence of state transitions. If the only runnable job blocks, the processor can be idle even though that job is unfinished.

## Try it in Python and Rust

Use the [paired lab guide](../examples/README.md#process) and run the matching experiment in both languages. Predict the result before running the checks.

- [Python source](../examples/python/labs.py)
- [Rust source](../examples/rust/labs.rs)

[Book and edition](https://research.cs.wisc.edu/wind/OSTEP/) · [Official v1.00 contents](https://research.cs.wisc.edu/wind/OSTEP/toc.pdf)
