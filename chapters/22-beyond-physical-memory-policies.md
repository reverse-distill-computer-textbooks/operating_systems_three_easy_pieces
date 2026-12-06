# 22. Beyond Physical Memory: Policies

*Virtualization · OSTEP v1.00 (2018) · Independent study notes*

## 22.1 Cache Management

RAM behaves as a cache for pageable data. Hit probability matters because backing-storage misses are orders of magnitude costlier than ordinary hits.

## 22.2 The Optimal Replacement Policy

The offline optimal policy removes the page whose next use is farthest away. It is an evaluation baseline, not an online policy.

## 22.3 A Simple Policy: FIFO

FIFO evicts oldest loaded; its misses can increase when frames are added. That anomaly is possible because cache contents are not nested.

## 22.4 Another Simple Policy: Random

Random replacement avoids policy-maintenance overhead, but has high short-run variance and cannot exploit recency systematically.

## 22.5 Using History: LRU

LRU ranks by most recent access; it does well on reuse-heavy workloads but scans larger than memory may evict hot pages.

## 22.6 Workload Examples

Evaluate sequential scans separately from locality-rich traces; average hit rate across one synthetic trace reveals little about alternate patterns.

## 22.7 Implementing Historical Algorithms

Exact recency on every access is expensive without hardware help. Approximation can collect hints rather than record all reads.

## 22.8 Approximating LRU

Clock gives referenced pages a second chance by clearing and testing access bits on a circular scan.

## 22.9 Considering Dirty Pages

Prefer clean victims if writeback is costly, balanced against discarding pages likely to be reused soon.

## 22.10 Other VM Policies

Prefetch and writeback policies influence fault service time as much as victim selection can. Tune separate dials separately.

## 22.11 Thrashing

When active working sets exceed RAM, paging can dominate useful computation. Reduce concurrent active demand rather than only switching eviction policies.

## 22.12 Summary

Run the paging lab, count misses, then explain one trace on which LRU performs poorly.

## Try it in Python and Rust

Use the [paired lab guide](../examples/README.md#paging) and run the matching experiment in both languages. Predict the result before running the checks.

- [Python source](../examples/python/labs.py)
- [Rust source](../examples/rust/labs.rs)

[Book and edition](https://research.cs.wisc.edu/wind/OSTEP/) · [Official v1.00 contents](https://research.cs.wisc.edu/wind/OSTEP/toc.pdf)
