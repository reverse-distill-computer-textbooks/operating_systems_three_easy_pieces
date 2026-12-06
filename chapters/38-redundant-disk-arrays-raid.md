# 38. Redundant Arrays of Inexpensive Disks (RAIDs)

*Persistence · OSTEP v1.00 (2018) · Independent study notes*

## 38.1 Interface And RAID Internals

Multiple drives provide one logical block device. Layout determines which disks serve each request and how failures are tolerated.

## 38.2 Fault Model

Specify whether a whole drive, sector, controller or correlated set can fail. A parity level rating does not cover every fault model.

## 38.3 How To Evaluate A RAID

Compare usable capacity, tolerance, sequential throughput, random requests and degraded/rebuild behavior. One number cannot rank all levels.

## 38.4 RAID Level 0: Striping

RAID 0 spreads blocks across disks. It improves parallel bandwidth but provides no redundancy.

## 38.5 RAID Level 1: Mirroring

RAID 1 writes copies and may read from either. Usable capacity in two-way mirroring is half of raw capacity.

## 38.6 RAID Level 4: Saving Space With Parity

A dedicated parity disk reconstructs one missing block using XOR with all remaining blocks, but small updates repeatedly touch the same parity disk.

## 38.7 RAID Level 5: Rotating Parity

Rotate parity across disks to distribute parity load. A small parity update can still need old data and old parity reads before two writes.

## 38.8 RAID Comparison: A Summary

With four equal drives, RAID 0 has four drive-equivalents of capacity, paired RAID 1 has two, single-parity RAID has three.

## 38.9 Other Interesting RAID Issues

Rebuild takes time and stresses surviving disks. RAID does not preserve old versions or make a backup.

## 38.10 Summary

Run the parity lab and recover each missing member once; try explaining why two missing data blocks exceed its guarantee.

## Try it in Python and Rust

Use the [paired lab guide](../examples/README.md#raid) and run the matching experiment in both languages. Predict the result before running the checks.

- [Python source](../examples/python/labs.py)
- [Rust source](../examples/rust/labs.rs)

[Book and edition](https://research.cs.wisc.edu/wind/OSTEP/) · [Official v1.00 contents](https://research.cs.wisc.edu/wind/OSTEP/toc.pdf)
