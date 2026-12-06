# 6. Mechanism: Limited Direct Execution

*Virtualization · OSTEP v1.00 (2018) · Independent study notes*

## 6.1 Basic Technique: Limited Direct Execution

Let user code run on the physical core so arithmetic is cheap. Hardware privilege and bounded transfer points are what make direct execution safe.

## 6.2 Problem #1: Restricted Operations

System calls transfer control to a kernel-selected handler, where the kernel validates arguments and authorization. A function call in user space does not raise privilege.

## 6.3 Problem #2: Switching Between Processes

An interrupting timer allows a kernel to regain control from a compute-bound program. A switch saves one context and restores another; not all kernel entries imply a switch.

## 6.4 Worried About Concurrency?

Interrupts and multiple processors permit overlapping kernel operations. Disabling local interrupts cannot serialize independent cores.

## 6.5 Summary

For a timeline, distinguish synchronous traps, asynchronous interrupts, privilege transitions, and process-context changes; they are four different facts.

## Try it in Python and Rust

Use the [paired lab guide](../examples/README.md#intro) and run the matching experiment in both languages. Predict the result before running the checks.

- [Python source](../examples/python/labs.py)
- [Rust source](../examples/rust/labs.rs)

[Book and edition](https://research.cs.wisc.edu/wind/OSTEP/) · [Official v1.00 contents](https://research.cs.wisc.edu/wind/OSTEP/toc.pdf)
