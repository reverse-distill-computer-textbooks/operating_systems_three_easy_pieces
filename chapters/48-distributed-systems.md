# 48. Distributed Systems

*Distribution · OSTEP v1.00 (2018) · Independent study notes*

## 48.1 Communication Basics

Messages cross process or machine boundaries; bytes need a framing and interpretation contract. A delivery endpoint is not shared memory.

## 48.2 Unreliable Communication Layers

An unreliable datagram can be lost, duplicated or reordered. The application must choose which guarantees it actually needs.

## 48.3 Reliable Communication Layers

Reliable transport handles many transmission faults, but cannot establish application durability or tell whether a disconnected peer applied an operation.

## 48.4 Communication Abstractions

Streams, datagrams and request/reply abstractions expose different boundaries. A stream requires the application to delimit records.

## 48.5 Remote Procedure Call (RPC)

RPC creates a local-looking call boundary, but latency, timeouts and partial failures differ radically from local calls; retry policies depend on semantics.

## 48.6 Summary

The retry lab demonstrates request IDs under a lost reply. Explain which state would also have to survive a server crash.

## Try it in Python and Rust

Use the [paired lab guide](../examples/README.md#retry) and run the matching experiment in both languages. Predict the result before running the checks.

- [Python source](../examples/python/labs.py)
- [Rust source](../examples/rust/labs.rs)

[Book and edition](https://research.cs.wisc.edu/wind/OSTEP/) · [Official v1.00 contents](https://research.cs.wisc.edu/wind/OSTEP/toc.pdf)
