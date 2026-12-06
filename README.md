# Operating Systems: Three Easy Pieces: Study Notes

Independent learning companion to [Operating Systems: Three Easy Pieces](https://research.cs.wisc.edu/wind/OSTEP/) by Remzi H. Arpaci-Dusseau and Andrea C. Arpaci-Dusseau. Follows the 51 numbered chapters of the August 2018 edition. The security chapters added to later online editions are outside this guide.

The Pages reader has not been published. Read the Markdown chapters below, or run the same site locally.

## How to study

Read the chapter for the idea, then run the same lab in Python and Rust. Predict the result first. Change one assumption (such as the workload or failure schedule) and explain what changed. The labs are deliberately small teaching models, not production implementations.

- [Runnable examples and prerequisites](examples/README.md)
- Chapter index below. The browser reader uses the same `chapters.json` for its sidebar, section navigation, and search.

To run the reader on your computer, clone the repo and run:

```sh
python3 -m http.server 8000
```

Open [localhost:8000](http://localhost:8000/). If the browser cannot load the syntax-highlighting or Markdown libraries, the Markdown chapters are still available directly in the repository.

## Chapters

### Orientation

- [1. A Dialogue on the Book](chapters/01-a-dialogue-on-the-book.md)
- [2. Introduction to Operating Systems](chapters/02-introduction-to-operating-systems.md)

### Virtualization

- [3. A Dialogue on Virtualization](chapters/03-a-dialogue-on-virtualization.md)
- [4. The Abstraction: The Process](chapters/04-the-abstraction-the-process.md)
- [5. Interlude: Process API](chapters/05-interlude-process-api.md)
- [6. Mechanism: Limited Direct Execution](chapters/06-mechanism-limited-direct-execution.md)
- [7. Scheduling: Introduction](chapters/07-scheduling-introduction.md)
- [8. Scheduling: The Multi-Level Feedback Queue](chapters/08-scheduling-the-multi-level-feedback-queue.md)
- [9. Scheduling: Proportional Share](chapters/09-scheduling-proportional-share.md)
- [10. Multiprocessor Scheduling](chapters/10-multiprocessor-scheduling.md)
- [11. Summary Dialogue on CPU Virtualization](chapters/11-summary-dialogue-on-cpu-virtualization.md)
- [12. A Dialogue on Memory Virtualization](chapters/12-a-dialogue-on-memory-virtualization.md)
- [13. The Abstraction: Address Spaces](chapters/13-the-abstraction-address-spaces.md)
- [14. Interlude: Memory API](chapters/14-interlude-memory-api.md)
- [15. Mechanism: Address Translation](chapters/15-mechanism-address-translation.md)
- [16. Segmentation](chapters/16-segmentation.md)
- [17. Free-Space Management](chapters/17-free-space-management.md)
- [18. Paging: Introduction](chapters/18-paging-introduction.md)
- [19. Paging: Faster Translations (TLBs)](chapters/19-paging-faster-translations-tlbs.md)
- [20. Paging: Smaller Tables](chapters/20-paging-smaller-tables.md)
- [21. Beyond Physical Memory: Mechanisms](chapters/21-beyond-physical-memory-mechanisms.md)
- [22. Beyond Physical Memory: Policies](chapters/22-beyond-physical-memory-policies.md)
- [23. Complete Virtual Memory Systems](chapters/23-complete-virtual-memory-systems.md)
- [24. Summary Dialogue on Memory Virtualization](chapters/24-summary-dialogue-on-memory-virtualization.md)

### Concurrency

- [25. A Dialogue on Concurrency](chapters/25-a-dialogue-on-concurrency.md)
- [26. Concurrency: An Introduction](chapters/26-concurrency-an-introduction.md)
- [27. Interlude: Thread API](chapters/27-interlude-thread-api.md)
- [28. Locks](chapters/28-locks.md)
- [29. Lock-based Concurrent Data Structures](chapters/29-lock-based-concurrent-data-structures.md)
- [30. Condition Variables](chapters/30-condition-variables.md)
- [31. Semaphores](chapters/31-semaphores.md)
- [32. Common Concurrency Problems](chapters/32-common-concurrency-problems.md)
- [33. Event-based Concurrency](chapters/33-event-based-concurrency.md)
- [34. Summary Dialogue on Concurrency](chapters/34-summary-dialogue-on-concurrency.md)

### Persistence

- [35. A Dialogue on Persistence](chapters/35-a-dialogue-on-persistence.md)
- [36. I/O Devices](chapters/36-i-o-devices.md)
- [37. Hard Disk Drives](chapters/37-hard-disk-drives.md)
- [38. Redundant Arrays of Inexpensive Disks (RAIDs)](chapters/38-redundant-disk-arrays-raid.md)
- [39. Interlude: Files and Directories](chapters/39-interlude-files-and-directories.md)
- [40. File System Implementation](chapters/40-file-system-implementation.md)
- [41. Locality and The Fast File System](chapters/41-locality-and-the-fast-file-system.md)
- [42. Crash Consistency: FSCK and Journaling](chapters/42-crash-consistency-fsck-and-journaling.md)
- [43. Log-structured File Systems](chapters/43-log-structured-file-systems.md)
- [44. Flash-based SSDs](chapters/44-flash-based-ssds.md)
- [45. Data Integrity and Protection](chapters/45-data-integrity-and-protection.md)
- [46. Summary Dialogue on Persistence](chapters/46-summary-dialogue-on-persistence.md)

### Distribution

- [47. A Dialogue on Distribution](chapters/47-a-dialogue-on-distribution.md)
- [48. Distributed Systems](chapters/48-distributed-systems.md)
- [49. Sun’s Network File System (NFS)](chapters/49-sun-s-network-file-system-nfs.md)
- [50. The Andrew File System (AFS)](chapters/50-the-andrew-file-system-afs.md)
- [51. Summary Dialogue on Distribution](chapters/51-summary-dialogue-on-distribution.md)

## Attribution

The notes, exercises, and code here are original study material. They are not the textbook or the publisher's code, figures, or exercises. The book title and authors identify the reference. The [MIT license](LICENSE) applies only to original material in this repository.
