# 20. Paging: Smaller Tables

*Virtualization · OSTEP v1.00 (2018) · Independent study notes*

## 20.1 Simple Solution: Bigger Pages

Larger pages shrink translation metadata and may expand TLB reach, but can waste space or allocate unused memory.

## 20.2 Hybrid Approach: Paging and Segments

A segmented paged design can maintain smaller separate tables but inherits constraints of the segment layout.

## 20.3 Multi-level Page Tables

A multilevel walk allocates lower tables only where there are mapped ranges. Sparse address spaces benefit at the cost of potentially more walk accesses.

## 20.4 Inverted Page Tables

An inverted table is organized by physical frame, so memory scales with physical frames rather than each virtual range. Lookup usually needs hashing or an auxiliary mechanism.

## 20.5 Swapping the Page Tables to Disk

Reclaiming cold page-table pages introduces a dependency for lookup; critical paging metadata cannot require an impossible recursive fault path.

## 20.6 Summary

For sparse mapping questions, count allocated intermediate and leaf pages, not all possible virtual entries.

## Try it in Python and Rust

Use the [paired lab guide](../examples/README.md#memory) and run the matching experiment in both languages. Predict the result before running the checks.

- [Python source](../examples/python/labs.py)
- [Rust source](../examples/rust/labs.rs)

[Book and edition](https://research.cs.wisc.edu/wind/OSTEP/) · [Official v1.00 contents](https://research.cs.wisc.edu/wind/OSTEP/toc.pdf)
