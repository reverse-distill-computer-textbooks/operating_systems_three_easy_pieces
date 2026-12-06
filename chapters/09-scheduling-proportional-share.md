# 9. Scheduling: Proportional Share

*Virtualization · OSTEP v1.00 (2018) · Independent study notes*

## 9.1 Basic Concept: Tickets Represent Your Share

Tickets carry weight: a holder of 3 of 10 tickets wins each independent draw with probability 0.3. Short windows need not match that share closely.

## 9.2 Ticket Mechanisms

Currency maps local tickets to global weights; transfer can delegate a blocked client's capacity; inflation must be constrained by a trust boundary.

## 9.3 Implementation

Pick a uniform index from zero up to total minus one; the first cumulative count larger than the index wins. Off-by-one errors bias draws.

## 9.4 An Example

For weights 2, 3, 1, indices 0–1 select A, 2–4 select B, and 5 selects C. Enumerating intervals catches arithmetic mistakes without statistical testing.

## 9.5 How To Assign Tickets?

Ticket allocation is a policy expressing entitlement. Equal users can be given equal weight even when one has more runnable threads than the other.

## 9.6 Why Not Deterministic?

Stride scheduling gives predictable allocation using a pass counter updated by inverse weight. New jobs and changing weights require care to prevent artificial head starts.

## 9.7 The Linux Completely Fair Scheduler (CFS)

The edition describes historical Linux CFS: weighted virtual runtime rises with actual service, slower for higher-weight tasks; low virtual runtime gets preference. This is not a claim about current Linux scheduler internals.

## 9.8 Summary

Lottery offers long-run proportionality, stride offers tighter short-run control, and neither substitutes for choosing an entitlement policy.

## Try it in Python and Rust

Use the [paired lab guide](../examples/README.md#tickets) and run the matching experiment in both languages. Predict the result before running the checks.

- [Python source](../examples/python/labs.py)
- [Rust source](../examples/rust/labs.rs)

[Book and edition](https://research.cs.wisc.edu/wind/OSTEP/) · [Official v1.00 contents](https://research.cs.wisc.edu/wind/OSTEP/toc.pdf)
