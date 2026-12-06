# 21. Beyond Physical Memory: Mechanisms

*Virtualization · OSTEP v1.00 (2018) · Independent study notes*

## 21.1 Swap Space

Swap is storage backing for pages not kept in physical RAM. A clean file-backed page can often be discarded and reread instead.

## 21.2 The Present Bit

A present bit separates a resident mapping from one requiring OS service; invalid addresses and protection failures are different cases.

## 21.3 The Page Fault

The fault handler determines whether recovery is legal, acquires a frame, loads or creates data, updates mapping, then retries the instruction when appropriate.

## 21.4 What If Memory Is Full?

If no free frame is available, reclaim a victim. A dirty page may have to write back before its frame can be reused.

## 21.5 Page Fault Control Flow

A successful refill requires keeping mapping updates synchronized, including invalidating stale translations when necessary.

## 21.6 When Replacements Really Occur

Reclaim can run in the background before memory is exhausted. This improves latency but choosing watermarks uses otherwise free capacity.

## 21.7 Summary

Distinguish protection fault, legal nonresident page, and translation cache miss when explaining a trace.

## Try it in Python and Rust

Use the [paired lab guide](../examples/README.md#paging) and run the matching experiment in both languages. Predict the result before running the checks.

- [Python source](../examples/python/labs.py)
- [Rust source](../examples/rust/labs.rs)

[Book and edition](https://research.cs.wisc.edu/wind/OSTEP/) · [Official v1.00 contents](https://research.cs.wisc.edu/wind/OSTEP/toc.pdf)
