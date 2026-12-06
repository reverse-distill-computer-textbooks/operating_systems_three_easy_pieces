# 13. The Abstraction: Address Spaces

*Virtualization · OSTEP v1.00 (2018) · Independent study notes*

## 13.1 Early Systems

Single-job arrangements could put the application at an agreed physical location. They avoided dynamic mappings at the cost of coexistence and isolation.

## 13.2 Multiprogramming and Time Sharing

Swapping whole jobs let multiple users share a machine, but saving and restoring all memory is too expensive for frequent switches.

## 13.3 The Address Space

The abstraction normally includes executable mappings, heap, stacks, libraries, and mappings for files. Real layouts need not match one textbook drawing.

## 13.4 Goals

Transparency keeps mapping details out of ordinary programs; efficiency limits overhead; protection constrains what each process can access.

## 13.5 Summary

Sketch two processes with identical virtual addresses and different frames; explain how sharing changes the frame equality.

## Try it in Python and Rust

Use the [paired lab guide](../examples/README.md#memory) and run the matching experiment in both languages. Predict the result before running the checks.

- [Python source](../examples/python/labs.py)
- [Rust source](../examples/rust/labs.rs)

[Book and edition](https://research.cs.wisc.edu/wind/OSTEP/) · [Official v1.00 contents](https://research.cs.wisc.edu/wind/OSTEP/toc.pdf)
