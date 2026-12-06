# 39. Interlude: Files and Directories

*Persistence · OSTEP v1.00 (2018) · Independent study notes*

## 39.1 Files And Directories

A file is an object identified by filesystem metadata; directories map names to objects. One object can have more than one name.

## 39.2 The File System Interface

File descriptors are process-local handles to open entries, which hold state such as offset. Paths are namespace lookups, not equivalent to descriptors.

## 39.3 Creating Files

Creation can fail because of permissions, exhaustion or races; an exclusive option helps enforce create-if-absent semantics.

## 39.4 Reading And Writing Files

Read and write can be short. Production code loops or uses helpers whose guarantees match the contract.

## 39.5 Reading And Writing, But Not Sequentially

Seek or positional I/O chooses an offset. A seek and subsequent read sharing one offset can race with another user of the same open description.

## 39.6 Shared File Table Entries: fork() And dup()

Duplicated descriptors and inherited descriptors can share a single open description and therefore one offset; reopening a path generally creates a separate description.

## 39.7 Writing Immediately With fsync()

A successful buffered write isn't a durability barrier. Check sync errors, and consider parent-directory sync when durable namespace updates matter.

## 39.8 Renaming Files

Within one filesystem, rename can replace a name atomically, but crash persistence still depends on filesystem and sync semantics.

## 39.9 Getting Information About Files

Metadata queries can report size, permissions and link count. A path can change between a metadata lookup and a later use.

## 39.10 Removing Files

Unlink removes a name; open handles and other names can keep the file data alive.

## 39.11 Making Directories

A directory is a filesystem object with rules around creation and parent traversal. Check the operation's returned status.

## 39.12 Reading Directories

Iteration order is unspecified unless the API promises otherwise. Sort explicitly for reproducible results and tolerate concurrent changes where appropriate.

## 39.13 Deleting Directories

Empty-directory removal is separate from unlinking a regular file. Recursive removal is a higher-level sequence.

## 39.14 Hard Links

A hard link refers to the same object, so modifications via either name refer to the same bytes. Hard links do not generally cross filesystems.

## 39.15 Symbolic Links

A symbolic link stores a path, and it can dangle; resolving a relative link uses the link's containing directory.

## 39.16 Permission Bits And Access Control Lists

Permissions authorize actions; access-control lists may express finer policies. Actual permissions also depend on the filesystem and credentials.

## 39.17 Making And Mounting A File System

Formatting creates filesystem structures; mounting attaches a filesystem to a namespace. They are different operations.

## 39.18 Summary

For the crash lab, ask separately whether readers see whole old-or-new bytes and whether an acknowledged name survives a crash.

## Try it in Python and Rust

Use the [paired lab guide](../examples/README.md#files) and run the matching experiment in both languages. Predict the result before running the checks.

- [Python source](../examples/python/labs.py)
- [Rust source](../examples/rust/labs.rs)

[Book and edition](https://research.cs.wisc.edu/wind/OSTEP/) · [Official v1.00 contents](https://research.cs.wisc.edu/wind/OSTEP/toc.pdf)
