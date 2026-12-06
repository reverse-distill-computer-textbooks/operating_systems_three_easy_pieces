# 23. Complete Virtual Memory Systems

*Virtualization · OSTEP v1.00 (2018) · Independent study notes*

## 23.1 VAX/VMS Virtual Memory

VAX/VMS illustrates how practical systems trade hardware constraints, page clustering and process isolation against global replacement choices.

## 23.2 The Linux Virtual Memory System

Linux brings together mappings, page cache, anonymous memory, reclaim and architecture-specific translations. The edition offers a snapshot, not today's exact implementation.

## 23.3 Summary

Follow a single anonymous page from mapping, through first write and reclaim, to reload; then contrast a read-only file-backed page.

## Try it in Python and Rust

Use the [paired lab guide](../examples/README.md#paging) and run the matching experiment in both languages. Predict the result before running the checks.

- [Python source](../examples/python/labs.py)
- [Rust source](../examples/rust/labs.rs)

[Book and edition](https://research.cs.wisc.edu/wind/OSTEP/) · [Official v1.00 contents](https://research.cs.wisc.edu/wind/OSTEP/toc.pdf)
