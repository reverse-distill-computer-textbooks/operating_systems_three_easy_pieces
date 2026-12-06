# 43. Log-structured File Systems

*Persistence · OSTEP v1.00 (2018) · Independent study notes*

## 43.1 Writing To Disk Sequentially

Coalesce many writes into large sequential transfers to reduce positioning overhead. Logical updates go to fresh locations.

## 43.2 Writing Sequentially And Effectively

Group new data and metadata into segments, with summaries that help identify records later.

## 43.3 How Much To Buffer?

Buffering longer can make writes more efficient but increases dirty memory, acknowledgment latency or lost volatile work unless durability is requested.

## 43.4 Problem: Finding Inodes

Inodes now move when updated, so a fixed inode number cannot directly encode disk location.

## 43.5 Solution Through Indirection: The Inode Map

An inode map connects stable inode numbers to current inode locations; the map itself must be findable after reboot.

## 43.6 Completing The Solution: The Checkpoint Region

A checkpoint records enough pointers to find current map pieces and start recovery.

## 43.7 Reading A File From Disk: A Recap

Read a file by locating the map, resolving its inode, then following its current block pointers. Cached metadata changes the I/O count.

## 43.8 What About Directories?

Directory updates also append and can span multiple objects. Recovery needs a defined ordering or grouping rule.

## 43.9 A New Problem: Garbage Collection

Eventually free segments run out. Cleaning copies currently live records out and reclaims the resulting empty segment.

## 43.10 Determining Block Liveness

To test liveness, compare segment metadata against the current inode or map, rather than assuming age alone means stale.

## 43.11 A Policy Question: Which Blocks To Clean, And When?

Cleaning sparsely live segments copies less data immediately; age can help choose blocks unlikely to change soon.

## 43.12 Crash Recovery And The Log

Recovery starts from a valid checkpoint and can scan forward using log metadata to recover later completed work.

## 43.13 Summary

Sequential writes avoid random overwrite cost; cleaning and lookup indirection remain costs rather than disappearing.

## Try it in Python and Rust

Use the [paired lab guide](../examples/README.md#flash) and run the matching experiment in both languages. Predict the result before running the checks.

- [Python source](../examples/python/labs.py)
- [Rust source](../examples/rust/labs.rs)

[Book and edition](https://research.cs.wisc.edu/wind/OSTEP/) · [Official v1.00 contents](https://research.cs.wisc.edu/wind/OSTEP/toc.pdf)
