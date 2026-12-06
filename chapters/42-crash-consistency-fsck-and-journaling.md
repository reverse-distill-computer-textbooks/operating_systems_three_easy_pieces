# 42. Crash Consistency: FSCK and Journaling

*Persistence · OSTEP v1.00 (2018) · Independent study notes*

## 42.1 A Detailed Example

Appending a block may update an inode, allocation map and data. A crash between these writes can make references and free space disagree.

## 42.2 Solution #1: The File System Checker

A checker walks structures and reconstructs consistency after a crash. A full scan grows with filesystem size and cannot infer lost user intent.

## 42.3 Solution #2: Journaling (or Write-Ahead Logging)

Write a transaction to the journal, ensure its commit evidence is durable, apply home writes, and checkpoint before reclaiming the log. Order matters.

## 42.4 Solution #3: Other Approaches

Copy-on-write can publish a new root after child data is safe, trading write amplification and space management for another update model.

## 42.5 Summary

For every crash point, classify recovery as old state or committed state. Seeing neither is an invariant failure.

## Try it in Python and Rust

Use the [paired lab guide](../examples/README.md#journal) and run the matching experiment in both languages. Predict the result before running the checks.

- [Python source](../examples/python/labs.py)
- [Rust source](../examples/rust/labs.rs)

[Book and edition](https://research.cs.wisc.edu/wind/OSTEP/) · [Official v1.00 contents](https://research.cs.wisc.edu/wind/OSTEP/toc.pdf)
