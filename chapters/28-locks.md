# 28. Locks

*Concurrency · OSTEP v1.00 (2018) · Independent study notes*

## 28.1 Locks: The Basic Idea

A lock serializes access to an invariant. Define what it guards before deciding which lines acquire it.

## 28.2 Pthread Locks

Pthread mutexes implement ownership and mutual exclusion; language-level wrappers add scoped cleanup. Mutexes need not be recursive or fair.

## 28.3 Building A Lock

A lock requires an atomic state transition when multiple contenders try to claim it. Splitting check and set lets both succeed.

## 28.4 Evaluating Locks

Evaluate safety, progress, fairness and overhead separately. An unfair mutex can still offer correct mutual exclusion.

## 28.5 Controlling Interrupts

Interrupt masking can protect code from local interrupt handlers in a narrowly controlled kernel context. It does not stop another core.

## 28.6 A Failed Attempt: Just Using Loads/Stores

If two contenders read free before either stores busy, both enter the critical section. The missing property is an indivisible claim.

## 28.7 Building Working Spin Locks with Test-And-Set

Atomic exchange returns the prior value while setting busy. Only one exchange sees free before a release.

## 28.8 Evaluating Spin Locks

Spinning costs CPU time and cache traffic. It can make sense for very short holds under limited contention, not for waiting on storage or network I/O.

## 28.9 Compare-And-Swap

Compare-and-swap changes state only when an expected value matches; retry logic must recompute from the latest observation.

## 28.10 Load-Linked and Store-Conditional

Load-linked and store-conditional succeed only when the reservation remains valid; spurious failure and retry handling are architecture-specific.

## 28.11 Fetch-And-Add

Fetch-and-add can assign tickets; a contender waits for the serving counter to equal its ticket. Ticket queues are fairer but can still create cache traffic.

## 28.12 Too Much Spinning: What Now?

If an owner is descheduled, spinning wastes a time slice. Blocking or a spin-then-park policy can help.

## 28.13 A Simple Approach: Just Yield, Baby

Yielding can let the owner run, but repeated rescheduling is not a notification mechanism and may produce excessive overhead.

## 28.14 Using Queues: Sleeping Instead Of Spinning

Parking puts the waiter to sleep; prepare-to-park and wakeup must cooperate so the wake is not lost between checking and blocking.

## 28.15 Different OS, Different Support

Operating systems expose different primitives for uncontended atomic fast paths and contended parking. Do not assume identical fairness.

## 28.16 Two-Phase Locks

Spin briefly for plausible imminent release, then park. The tipping point depends on contention, CPU availability, and expected hold duration.

## 28.17 Summary

For each lock design, present the claim's atomic step and show why a contender can eventually progress under stated assumptions.

## Try it in Python and Rust

Use the [paired lab guide](../examples/README.md#threads) and run the matching experiment in both languages. Predict the result before running the checks.

- [Python source](../examples/python/labs.py)
- [Rust source](../examples/rust/labs.rs)

[Book and edition](https://research.cs.wisc.edu/wind/OSTEP/) · [Official v1.00 contents](https://research.cs.wisc.edu/wind/OSTEP/toc.pdf)
