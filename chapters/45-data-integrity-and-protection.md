# 45. Data Integrity and Protection

*Persistence · OSTEP v1.00 (2018) · Independent study notes*

## 45.1 Disk Failure Modes

Drives can fail entirely, encounter unreadable sectors, or return incorrect data. Choose checks suited to the failure rather than assuming fail-stop.

## 45.2 Handling Latent Sector Errors

Redundancy can reconstruct a sector if the failure is detected and enough healthy copies or parity are available.

## 45.3 Detecting Corruption: The Checksum

A checksum is compact evidence that read bytes differ from expected bytes. It detects likely accidental change, not authenticity against a motivated adversary.

## 45.4 Using Checksums

Store and verify checksums along the read path; redundancy gives recovery whereas the checksum supplies detection.

## 45.5 A New Problem: Misdirected Writes

Bind a record to the expected address or object identity so valid data written to the wrong location is distinguishable.

## 45.6 One Last Problem: Lost Writes

Bind data to the expected generation or transaction state to catch stale but otherwise valid bytes.

## 45.7 Scrubbing

Periodic scrubbing reads rarely accessed data, checks it and repairs from known-good redundancy before failures compound.

## 45.8 Overheads Of Checksumming

Checksumming costs CPU and metadata space; parallelism and hardware support can reduce overhead without eliminating the integrity requirement.

## 45.9 Summary

Error reporting, detection, correction and prevention are separate. A passing checksum alone proves neither freshness nor correct placement.

## Try it in Python and Rust

Use the [paired lab guide](../examples/README.md#raid) and run the matching experiment in both languages. Predict the result before running the checks.

- [Python source](../examples/python/labs.py)
- [Rust source](../examples/rust/labs.rs)

[Book and edition](https://research.cs.wisc.edu/wind/OSTEP/) · [Official v1.00 contents](https://research.cs.wisc.edu/wind/OSTEP/toc.pdf)
