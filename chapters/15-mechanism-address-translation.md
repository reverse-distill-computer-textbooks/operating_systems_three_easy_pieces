# 15. Mechanism: Address Translation

*Virtualization · OSTEP v1.00 (2018) · Independent study notes*

## 15.1 Assumptions

A contiguous placement model assumes one physical range per process. Relaxing that constraint is the motivation for segmentation and paging.

## 15.2 An Example

For base 4096 and bound 256, virtual offset 12 resolves to 4108; offset 256 fails if the bound is the exclusive length.

## 15.3 Dynamic (Hardware-based) Relocation

Hardware adds the base dynamically so the same program can run at different placements without rewriting all addresses.

## 15.4 Hardware Support: A Summary

Translation hardware needs protected base and bounds state plus checks during memory access. Kernel validation after an access would be too late.

## 15.5 Operating System Issues

The OS selects a contiguous free region, initializes translation registers and saves or restores them when switching jobs.

## 15.6 Summary

Test the first byte, last legal byte, and first illegal byte before trusting a translation function.

## Try it in Python and Rust

Use the [paired lab guide](../examples/README.md#memory) and run the matching experiment in both languages. Predict the result before running the checks.

- [Python source](../examples/python/labs.py)
- [Rust source](../examples/rust/labs.rs)

[Book and edition](https://research.cs.wisc.edu/wind/OSTEP/) · [Official v1.00 contents](https://research.cs.wisc.edu/wind/OSTEP/toc.pdf)
