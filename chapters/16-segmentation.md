# 16. Segmentation

*Virtualization · OSTEP v1.00 (2018) · Independent study notes*

## 16.1 Segmentation: Generalized Base/Bounds

Associate independent base, length and permissions with code, heap, and stack to avoid allocating gaps physically.

## 16.2 Which Segment Are We Referring To?

A selector or high address bits identify the segment; remaining bits give the displacement. Resolution checks the selected segment's bounds.

## 16.3 What About The Stack?

A downward-growing segment can represent offsets below a top boundary; use signed displacement or subtraction deliberately.

## 16.4 Support for Sharing

Read-only code can map into multiple processes; permissions make the shared frame safe to use without giving writers access.

## 16.5 Fine-grained vs. Coarse-grained Segmentation

Many small segments model object layouts well but increase metadata and management costs. Coarse segments are a simpler compromise.

## 16.6 OS Support

Variable-sized physical segments cause external fragmentation; compaction or smarter placement costs time.

## 16.7 Summary

Contrast unused space inside an allocation with holes between allocations. Segmentation avoids one while exposing the other.

## Try it in Python and Rust

Use the [paired lab guide](../examples/README.md#memory) and run the matching experiment in both languages. Predict the result before running the checks.

- [Python source](../examples/python/labs.py)
- [Rust source](../examples/rust/labs.rs)

[Book and edition](https://research.cs.wisc.edu/wind/OSTEP/) · [Official v1.00 contents](https://research.cs.wisc.edu/wind/OSTEP/toc.pdf)
