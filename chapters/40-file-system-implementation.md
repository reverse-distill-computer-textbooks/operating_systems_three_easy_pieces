# 40. File System Implementation

*Persistence · OSTEP v1.00 (2018) · Independent study notes*

## 40.1 The Way To Think

Separate structures on storage from the operations that read or modify them. Practice both diagramming the layout and tracing a request.

## 40.2 Overall Organization

A toy layout can have superblock, allocation maps, inode area and data blocks. The superblock records how to interpret the rest.

## 40.3 File Organization: The Inode

An inode stores object metadata and data locations. Direct pointers are cheap for small files; indirection adds reach with extra lookup cost.

## 40.4 Directory Organization

Directory entries associate name with inode number. Lookup and directory encoding are design choices distinct from file block mapping.

## 40.5 Free Space Management

Bitmaps track available blocks and inodes. Allocation must coordinate updates with references so crashes do not create unnoticed double ownership.

## 40.6 Access Paths: Reading and Writing

A lookup may read several directories and inodes before file data; a write can touch allocation and metadata as well.

## 40.7 Caching and Buffering

Page or buffer caches reduce repeated reads and collect writes. They trade latency and efficiency against dirty-state management.

## 40.8 Summary

Count metadata traffic on a cold path, then state which reads could hit cache on the warm path.

## Try it in Python and Rust

Use the [paired lab guide](../examples/README.md#journal) and run the matching experiment in both languages. Predict the result before running the checks.

- [Python source](../examples/python/labs.py)
- [Rust source](../examples/rust/labs.rs)

[Book and edition](https://research.cs.wisc.edu/wind/OSTEP/) · [Official v1.00 contents](https://research.cs.wisc.edu/wind/OSTEP/toc.pdf)
