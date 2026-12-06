# 41. Locality and The Fast File System

*Persistence · OSTEP v1.00 (2018) · Independent study notes*

## 41.1 The Problem: Poor Performance

Old allocation policies produced distant data blocks and metadata, making mechanical positioning dominate even for logical sequential reads.

## 41.2 FFS: Disk Awareness Is The Solution

Allocate related things near each other to reduce physical movement. Mechanical geometry motivated the original heuristics.

## 41.3 Organizing Structure: The Cylinder Group

Group nearby storage with its own metadata so common reads need fewer long movements across disk regions.

## 41.4 Policies: How To Allocate Files and Directories

Place a file near its containing directory when feasible; spread directories to avoid exhausting any one group.

## 41.5 Measuring File Locality

Locality measures distinguish logical adjacency from physical proximity. A filesystem can have contiguous bytes in a file but poor inode-to-data locality.

## 41.6 The Large-File Exception

A very large file should not consume all local capacity; periodically place pieces in other groups to preserve room for neighboring files.

## 41.7 A Few Other Things About FFS

Small fragments reduce slack for small files; their allocation adds complexity. The best layout depends on the workload and device.

## 41.8 Summary

FFS made allocation policy aware of likely future accesses. Preserve the principle even when modern storage geometry differs.

## Try it in Python and Rust

Use the [paired lab guide](../examples/README.md#disk) and run the matching experiment in both languages. Predict the result before running the checks.

- [Python source](../examples/python/labs.py)
- [Rust source](../examples/rust/labs.rs)

[Book and edition](https://research.cs.wisc.edu/wind/OSTEP/) · [Official v1.00 contents](https://research.cs.wisc.edu/wind/OSTEP/toc.pdf)
