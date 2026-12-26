# The library under rustc

These Cargo packages compile the library's own sources with rustc. Most of the library is in Rattle's Rust dialect, so ordinary Rust tools can check and test it in seconds.

This is only a quick check. It proves nothing, and Rattle may still refuse the code or run it differently. What counts is `bazel build` and `bazel test`.

`gateway` has contracts, which rustc can't read. Its `build.rs` leaves out the lines that only Rattle knows.
