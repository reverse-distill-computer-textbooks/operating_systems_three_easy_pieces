# 14. Interlude: Memory API

*Virtualization · OSTEP v1.00 (2018) · Independent study notes*

## 14.1 Types of Memory

Automatic objects track scope or stack frames; heap allocations can outlive a call until they are explicitly released or managed by ownership or garbage collection.

## 14.2 The malloc() Call

C malloc reserves aligned storage for a byte count. It may fail and does not initialize ordinary allocations; object lifetimes differ in Python and Rust.

## 14.3 The free() Call

C free needs a live allocated base pointer once, after last use. Rust ownership prevents many invalid release patterns in safe Rust.

## 14.4 Common Errors

When reviewing unsafe components, check size calculations, initialization, lifetime, aliasing, and cleanup on every error path. Bounds checks and owned containers avoid many of these errors.

## 14.5 Underlying OS Support

Allocators manage blocks in user space and request larger regions from the OS; a small allocation need not trigger a system call.

## 14.6 Other Calls

calloc initializes bytes; realloc may move the allocation. Higher-level containers add length and capacity invariants.

## 14.7 Summary

Use Rust Vec and Python bytearray in normal application code; treat a low-level allocator model as an explanation, not an implementation recommendation.

## Try it in Python and Rust

Use the [paired lab guide](../examples/README.md#memory) and run the matching experiment in both languages. Predict the result before running the checks.

- [Python source](../examples/python/labs.py)
- [Rust source](../examples/rust/labs.rs)

[Book and edition](https://research.cs.wisc.edu/wind/OSTEP/) · [Official v1.00 contents](https://research.cs.wisc.edu/wind/OSTEP/toc.pdf)
