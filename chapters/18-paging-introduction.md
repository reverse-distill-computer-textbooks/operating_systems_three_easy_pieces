# 18. Paging: Introduction

*Virtualization · OSTEP v1.00 (2018) · Independent study notes*

## 18.1 A Simple Example And Overview

Split address into page number and offset. With 4 KiB pages, 0x2345 has virtual page 2 and offset 0x345.

## 18.2 Where Are Page Tables Stored?

Page tables live in memory; privileged state tells the hardware how to find a process's current table.

## 18.3 What’s Actually In The Page Table?

A page-table entry can carry frame number, permissions, presence, accessed and dirty state; exact flags depend on the architecture.

## 18.4 Paging: Also Too Slow

A naive walk adds memory operations to each access, motivating a cache of resolved translations.

## 18.5 A Memory Trace

Sequential accesses reuse translations within each page; jumping by at least one page can make translations miss even when each load is small.

## 18.6 Summary

Paging makes physical placement flexible but introduces table space, walk cost, and possible unused bytes in the final page.

## Try it in Python and Rust

Use the [paired lab guide](../examples/README.md#memory) and run the matching experiment in both languages. Predict the result before running the checks.

- [Python source](../examples/python/labs.py)
- [Rust source](../examples/rust/labs.rs)

[Book and edition](https://research.cs.wisc.edu/wind/OSTEP/) · [Official v1.00 contents](https://research.cs.wisc.edu/wind/OSTEP/toc.pdf)
