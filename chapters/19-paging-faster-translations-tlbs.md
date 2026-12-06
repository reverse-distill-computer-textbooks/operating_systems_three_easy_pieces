# 19. Paging: Faster Translations (TLBs)

*Virtualization · OSTEP v1.00 (2018) · Independent study notes*

## 19.1 TLB Basic Algorithm

A translation cache maps page identifiers to physical frames and permissions. On a hit, combine the translated frame with the unchanged offset.

## 19.2 Example: Accessing An Array

One sequential pass touching four 4 KiB pages usually needs at least one translation fill per page if starting cold, not one per element.

## 19.3 Who Handles The TLB Miss?

Hardware walkers and software refill handlers move the same table lookup work into different layers of the machine.

## 19.4 TLB Contents: What’s In There?

An entry contains page identity, frame identity, and protection metadata. The translation cache is not the data cache.

## 19.5 TLB Issue: Context Switches

A switch must prevent stale hits from a prior address space, through flushing or tagged address-space IDs, plus invalidation for mapping changes.

## 19.6 Issue: Replacement Policy

Small caches make replacement matter. A cycle of just over the capacity can miss repeatedly under LRU.

## 19.7 A Real TLB Entry

Real entries can include an address-space tag, page size and mode-specific permissions; use the machine specification for exact interpretation.

## 19.8 Summary

A TLB miss does not imply a page fault: the mapping may exist and be resident.

## Try it in Python and Rust

Use the [paired lab guide](../examples/README.md#memory) and run the matching experiment in both languages. Predict the result before running the checks.

- [Python source](../examples/python/labs.py)
- [Rust source](../examples/rust/labs.rs)

[Book and edition](https://research.cs.wisc.edu/wind/OSTEP/) · [Official v1.00 contents](https://research.cs.wisc.edu/wind/OSTEP/toc.pdf)
