# Paired OSTEP experiments

These are independent companion examples, not ports of the book's C programs, not a kernel, and not homework answer keys. Both versions use only the standard library. Run the same lab in each language, then vary its inputs. Python 3.9+ and Rust 1.65+; commands below use a Unix-like shell.

```sh
python3 examples/python/labs.py all
rustc --edition=2021 examples/rust/labs.rs -o /tmp/ostep-labs
/tmp/ostep-labs all
```

A named run substitutes the name below for `all`. A successful full run prints 15 `ok` lines. A broken invariant exits nonzero. Do not use the files lab as a power-cut test; it only writes inside a new temporary directory. The event and retry labs do not open network sockets.

## Intro
**2, 6:** Simulate two load/increment/store sequences. Both loads see zero; both stores write one. Reorder the second load after the first store and predict the result. This is a scheduling model, not a demonstration of Python or Rust's memory model.

## Process
**4–5:** Start another program image, capture its stdout, and observe exit status 7. Explain why a parent can observe the text even though the child reports failure. Python starts a new interpreter; Rust restarts the example executable with a private child flag. Neither claims to expose POSIX fork directly.

## CPU
**7–8, 10:** Trace FIFO and round robin on service times [8, 2, 1], with all arrivals at zero and no I/O. With quantum 2 the completion times become [11, 4, 5], but the long job still finishes at 11. Add a simulated switching cost to determine when a shorter quantum starts hurting. The lab models a single queue, not full MLFQ or a multiprocessor scheduler.

## Tickets
**9:** Enumerate every ticket for weights [2, 3, 1]. Draw 600 samples uniformly to compare observed share with the exact weights. Deterministic tests check boundaries rather than randomness.

## Memory
**13–20:** Translate 0x2345 for two tasks using 4 KiB pages. Identify the unchanged offset and the different frame number. Add a write operation that rejects a read-only mapping before returning its physical address. This model focuses on page translation, not allocation, segmentation or TLB replacement.

## Paging
**21–23:** Run FIFO and LRU on the same page trace. FIFO goes from 9 misses to 10 as capacity increases from three to four frames. Try [1, 2, 3, 4] cyclically with three frames and explain the results.

## Threads
**26–29, 32:** Verify four workers performing 250 guarded increments each. Explain why a successful run of unguarded code would not prove safety. Replace one global counter with four local counters and sum them only after joining.

## Queue
**30–31:** A buffer of capacity two carries three values in order. Explain why the third send might block without the consumer. Python uses a sentinel; Rust uses sender closure. Change the capacity to one and predict which correctness properties remain.

## Events
**33, 36:** Process one item per ready source before requeuing. Contrast the result with draining source A entirely before returning to source B. Modeling only ready sources shows the loop's scheduling job without relying on platform I/O.

## Disk
**37, 41:** Compare head movement for FIFO and an upward-then-downward sweep: 152 versus 100 tracks. Add rotational latency and explain why track movement alone cannot predict exact latency.

## Raid
**38, 45:** XOR three bytes to create parity, then reconstruct each missing byte individually. Show two distinct completions satisfying parity when two bytes are absent. The lab does not detect silent data corruption or simulate rebuild I/O.

## Files
**39:** Write a new file, sync its data, and replace the destination name. Confirm old and new names behave as expected after rename. Discuss why durable replacement after power loss can also require a parent-directory sync and correct filesystem and hardware assumptions.

## Journal
**40, 42:** Replay every possible prefix of prepare and commit events. Expected values: [0, 0, 13, 13, 21]. Explain what breaks if a commit can persist before its prepare. The model assumes atomic entries and a durable prefix, and does not implement a real journal.

## Flash
**43–44:** An append-only map has two versions of alpha and one of beta. Identify the obsolete record and copy only live records during a simulated cleaning pass. Add more overwrites and measure copied records per reclaimed record. The model omits physical erase blocks and wear.

## Retry
**48–50:** Simulate a reply loss after the server increments successfully. A repeated request ID returns the stored result without incrementing twice. Correctness across reboot additionally requires persisting both the mutation and the result together; the lab deliberately stores neither on disk.
