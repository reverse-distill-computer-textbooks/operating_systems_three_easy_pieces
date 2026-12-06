# 44. Flash-based SSDs

*Persistence · OSTEP v1.00 (2018) · Independent study notes*

## 44.1 Storing a Single Bit

Flash cells store information in threshold states. More bits per cell demand finer discrimination and can trade endurance or speed for density.

## 44.2 From Bits to Banks/Planes

Channels, dies, planes, blocks and pages expose different units of parallelism and operation. Do not conflate erase blocks with read pages.

## 44.3 Basic Flash Operations

Read/write on pages and erase on groups; writes cannot arbitrarily replace existing programmed values in place.

## 44.4 Flash Performance And Reliability

Read, program and erase have different latencies and reliability characteristics. Distribution tails can matter more than averages.

## 44.5 From Raw Flash to Flash-Based SSDs

A flash translation layer maps logical blocks to physical flash pages so normal applications see a familiar block device.

## 44.6 FTL Organization: A Bad Approach

Mapping each logical location directly to one physical position can force erasing and rewriting an entire group on small changes.

## 44.7 A Log-Structured FTL

Write changed pages to new positions and update the mapping. The old versions become garbage.

## 44.8 Garbage Collection

Cleaning preserves still-live pages before erasing a victim block. Higher utilization generally leaves less free space for efficient cleaning.

## 44.9 Mapping Table Size

Page-level mapping offers flexibility but uses more memory; coarse mappings save memory and can increase relocation work.

## 44.10 Wear Leveling

Wear leveling spreads erase cycles to avoid burning out a local set; moving cold data itself costs writes.

## 44.11 SSD Performance And Cost

Compare sustained performance, tail latency, endurance, capacity and price rather than advertised peak reads alone.

## 44.12 Summary

Use segment liveness as the bridge from LFS: fresh writes simplify update placement but complicate reclamation.

## Try it in Python and Rust

Use the [paired lab guide](../examples/README.md#flash) and run the matching experiment in both languages. Predict the result before running the checks.

- [Python source](../examples/python/labs.py)
- [Rust source](../examples/rust/labs.rs)

[Book and edition](https://research.cs.wisc.edu/wind/OSTEP/) · [Official v1.00 contents](https://research.cs.wisc.edu/wind/OSTEP/toc.pdf)
