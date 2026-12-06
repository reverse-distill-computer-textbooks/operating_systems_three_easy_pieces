# 49. Sun’s Network File System (NFS)

*Distribution · OSTEP v1.00 (2018) · Independent study notes*

## 49.1 A Basic Distributed File System

A remote filesystem offers familiar file calls while moving state across a network. Performance and consistency need explicit treatment.

## 49.2 On To NFS

Classic NFS focused on interoperable RPC against remote filesystem objects; the examples here describe historical versions.

## 49.3 Focus: Simple And Fast Server Crash Recovery

Clients can retain useful state while the server recovers; application-level retries bridge outages only if the operation protocol permits them.

## 49.4 Key To Fast Crash Recovery: Statelessness

A stateless server avoids volatile per-client open tables in core historical protocol operations. Persistent storage state still exists.

## 49.5 The NFSv2 Protocol

Stable file handles and explicit offsets carry addressing information without relying on per-client implicit offsets on the server.

## 49.6 From Protocol To Distributed File System

Client-side translation combines local file calls with remote requests and caching; not every call becomes a round trip.

## 49.7 Handling Server Failure With Idempotent Operations

Replaying a fixed-offset overwrite can be safe in a simple model, while redoing an append or increment is generally unsafe. Concurrency changes assumptions.

## 49.8 Improving Performance: Client-side Caching

Client caching saves network and server work, but clients must decide when cached data is stale.

## 49.9 The Cache Consistency Problem

Two clients can observe different versions when one has an unexpired cached copy. Immediate visibility is not automatic.

## 49.10 Assessing NFS Cache Consistency

Define guarantees by comparing real-time operations with permitted observations; do not confuse close-to-open behavior with full linearizability.

## 49.11 Implications On Server-Side Write Buffering

If the server acknowledges unstable writes without the protocol making that visible, a crash can violate client durability expectations.

## 49.12 Summary

Explain how refresh policy influences both visible staleness and network traffic. Historical NFS behavior is not a promise about all modern versions.

## Try it in Python and Rust

Use the [paired lab guide](../examples/README.md#retry) and run the matching experiment in both languages. Predict the result before running the checks.

- [Python source](../examples/python/labs.py)
- [Rust source](../examples/rust/labs.rs)

[Book and edition](https://research.cs.wisc.edu/wind/OSTEP/) · [Official v1.00 contents](https://research.cs.wisc.edu/wind/OSTEP/toc.pdf)
