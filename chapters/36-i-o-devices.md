# 36. I/O Devices

*Persistence · OSTEP v1.00 (2018) · Independent study notes*

## 36.1 System Architecture

The processor, memory and devices connect through a hierarchy. Bandwidth and latency differ substantially across links.

## 36.2 A Canonical Device

A basic device exposes status, commands and data. Real devices may use queues and descriptors instead of a single register per operation.

## 36.3 The Canonical Protocol

The driver checks availability, provides command/data, and observes completion. Keep completion separate from submission.

## 36.4 Lowering CPU Overhead With Interrupts

Interrupts reduce busy waiting on slow or sporadic work; polling can suit very fast or sustained workloads where interrupt overhead dominates.

## 36.5 More Efficient Data Movement With DMA

DMA moves data without a per-byte CPU copy. Driver still configures buffers and must account for mapping, ownership and completion.

## 36.6 Methods Of Device Interaction

Port-based and memory-mapped I/O use different instruction paths. MMIO ordering and compiler behavior cannot be assumed from ordinary memory accesses.

## 36.7 Fitting Into The OS: The Device Driver

A device driver adapts hardware specifics to a common OS interface, including errors and scheduling the lifecycle of requests.

## 36.8 Case Study: A Simple IDE Disk Driver

The IDE case illustrates issuing controller commands, maintaining request state and handling completion; it is historical, not a modern implementation manual.

## 36.9 Historical Notes

Device interfaces evolve toward greater queue depth and parallelism, but submit, transfer, completion and error handling remain recognizable.

## 36.10 Summary

For an exam diagram, identify what CPU instructions do and when autonomous hardware is doing work.

## Try it in Python and Rust

Use the [paired lab guide](../examples/README.md#events) and run the matching experiment in both languages. Predict the result before running the checks.

- [Python source](../examples/python/labs.py)
- [Rust source](../examples/rust/labs.rs)

[Book and edition](https://research.cs.wisc.edu/wind/OSTEP/) · [Official v1.00 contents](https://research.cs.wisc.edu/wind/OSTEP/toc.pdf)
