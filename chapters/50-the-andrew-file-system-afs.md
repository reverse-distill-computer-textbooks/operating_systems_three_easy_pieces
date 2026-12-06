# 50. The Andrew File System (AFS)

*Distribution · OSTEP v1.00 (2018) · Independent study notes*

## 50.1 AFS Version 1

The initial design cached whole files on clients so repeated accesses could be local.

## 50.2 Problems with Version 1

Repeated checks with the server and pathname processing could still overwhelm it as clients scaled up.

## 50.3 Improving the Protocol

Stable IDs and server-driven invalidation reduce request volume relative to polling on every relevant access.

## 50.4 AFS Version 2

AFSv2 caches data and callbacks, transferring work to the server when updates invalidate other cached copies.

## 50.5 Cache Consistency

Clients use a previously validated copy until invalidation or a recovery boundary. Session semantics do not imply immediate coherence for arbitrary concurrent edits.

## 50.6 Crash Recovery

After losing callback state, re-establish what is safe to trust rather than silently continuing with stale assumptions.

## 50.7 Scale And Performance Of AFSv2

Caching is particularly attractive for read-mostly shared trees. Large writes or high contention alter network and server costs.

## 50.8 AFS: Other Improvements

Volumes and administrative features matter to manageability even when not part of the cache-consistency mechanism.

## 50.9 Summary

Compare NFS-style validation with AFS callbacks in a read-heavy example and in a high-churn example; the maintenance traffic differs.

## Try it in Python and Rust

Use the [paired lab guide](../examples/README.md#retry) and run the matching experiment in both languages. Predict the result before running the checks.

- [Python source](../examples/python/labs.py)
- [Rust source](../examples/rust/labs.rs)

[Book and edition](https://research.cs.wisc.edu/wind/OSTEP/) · [Official v1.00 contents](https://research.cs.wisc.edu/wind/OSTEP/toc.pdf)
