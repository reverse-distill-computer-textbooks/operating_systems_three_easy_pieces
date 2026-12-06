# 2. Introduction to Operating Systems

*Orientation · OSTEP v1.00 (2018) · Independent study notes*

## 2.1 Virtualizing The CPU

A physical core runs one instruction stream at a time; the scheduler repeatedly changes which saved context it executes. Run two CPU-bound jobs on one core: both advance, but neither receives a full core continuously.

## 2.2 Virtualizing Memory

A virtual address is meaningful in a particular address space. Two processes can both use virtual address 0x4000 and refer to different physical frames, while explicitly shared mappings can deliberately refer to the same frame.

## 2.3 Concurrency

Shared-state correctness must survive all permitted interleavings. Two threads can both read counter 0 and then both store 1; the arithmetic is correct but the combined operations lose an update.

## 2.4 Persistence

A successful memory store does not mean bytes survive loss of power. Identify the persistence boundary, e.g. a file sync plus any necessary directory sync for a rename.

## 2.5 Design Goals

Fast execution, isolation, reliability, and useful abstractions pull in different directions. Ask which constraint is non-negotiable before comparing implementations.

## 2.6 Some History

Batch systems improved machine utilization; time sharing additionally made interactive response matter. Historical designs trade different scarce resources.

## 2.7 Summary

Virtualization isolates resources, concurrency coordinates overlap, and persistence tolerates loss of volatile state. For an exam, name the mechanism as well as the abstraction.

## Try it in Python and Rust

Use the [paired lab guide](../examples/README.md#intro) and run the matching experiment in both languages. Predict the result before running the checks.

- [Python source](../examples/python/labs.py)
- [Rust source](../examples/rust/labs.rs)

[Book and edition](https://research.cs.wisc.edu/wind/OSTEP/) · [Official v1.00 contents](https://research.cs.wisc.edu/wind/OSTEP/toc.pdf)
