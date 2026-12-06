# 17. Free-Space Management

*Virtualization · OSTEP v1.00 (2018) · Independent study notes*

## 17.1 Assumptions

External fragmentation matters when free blocks are variable and nonadjacent holes cannot satisfy a contiguous request.

## 17.2 Low-level Mechanisms

Splitting trims a large hole; coalescing joins adjacent returned regions. Keep metadata or boundary information consistent when changing neighbors.

## 17.3 Basic Strategies

First-fit scans for an adequate hole, best-fit minimizes immediate remainder, and neither guarantees lower fragmentation for every workload.

## 17.4 Other Approaches

Size-class caches speed common sizes; buddies split and merge power-of-two blocks at the price of rounding up requests.

## 17.5 Summary

If two 16-byte holes are separated by live data, a 24-byte request cannot use both in a contiguous allocator.

## Try it in Python and Rust

Use the [paired lab guide](../examples/README.md#memory) and run the matching experiment in both languages. Predict the result before running the checks.

- [Python source](../examples/python/labs.py)
- [Rust source](../examples/rust/labs.rs)

[Book and edition](https://research.cs.wisc.edu/wind/OSTEP/) · [Official v1.00 contents](https://research.cs.wisc.edu/wind/OSTEP/toc.pdf)
