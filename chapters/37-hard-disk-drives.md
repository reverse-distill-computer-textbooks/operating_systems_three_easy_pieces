# 37. Hard Disk Drives

*Persistence · OSTEP v1.00 (2018) · Independent study notes*

## 37.1 The Interface

The device exposes logical blocks; exact geometry is usually hidden. Sequential locality still often matters.

## 37.2 Basic Geometry

Platters rotate, arms seek tracks, and heads access sectors. Seek and rotational delay are separate.

## 37.3 A Simple Disk Drive

A positional delay happens before data transfer. Requests next to current position can avoid much of the mechanical overhead.

## 37.4 I/O Time: Doing The Math

At 7200 RPM, one revolution is about 8.33 ms, so average rotation under a uniform arrival assumption is 4.17 ms. Add seek and transfer to estimate service.

## 37.5 Disk Scheduling

Elevator-style ordering balances movement and waiting, while shortest positioning seeks throughput but can favor nearby requests.

## 37.6 Summary

Do not apply the mechanical seek/rotation model directly to SSDs; queueing and internal device architecture still matter.

## Try it in Python and Rust

Use the [paired lab guide](../examples/README.md#disk) and run the matching experiment in both languages. Predict the result before running the checks.

- [Python source](../examples/python/labs.py)
- [Rust source](../examples/rust/labs.rs)

[Book and edition](https://research.cs.wisc.edu/wind/OSTEP/) · [Official v1.00 contents](https://research.cs.wisc.edu/wind/OSTEP/toc.pdf)
