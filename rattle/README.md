# Rattle side of the benchmark

`src/main.rt` is written in Rattle's Rust dialect (`#![dialect(Rust)]`), so the
three kernels are line-for-line the Rust ones in `../rust/src/main.rs`.

Building requires a bootstrapped Rattle compiler (`build/rattle`), which takes
hours and 32 GiB of RAM (see the Rattle README). `--unproved` skips proofs but
still needs that compiler; there is no prebuilt binary.

Steps once you have `rattle/build/rattle` and bazel:

```sh
# 1. build std .rti files once
(cd /path/to/rattle/rattle && bazel build --output_groups=code //library/{core,os,access,heap,global,alloc,std})

# 2. point MODULE.bazel at your checkout, then either use bazel:
bazel build :bench
./bazel-bin/bench

# ... or call the compiler directly (same flags the Rattle README uses):
/path/to/rattle/build/rattle build --unproved --crate-name bench --output bench \
  --library-crates core,os,access,heap,global,alloc,std \
  core=bazel-bin/library/core/core.rti … \
  bench=src/main.rt,core,std
```

Or from the repo root: `RATTLE=... RATTLE_LIBS=... scripts/compare.sh`.
