`carbonite` is a host side CLI tool used to finalize Android APIs

# Development

During development, verify that the code compiles via `cargo check`. Once it
does, verify that the tests pass via `cargo test`.

As the final step, verify that everything works in soong via `atest
--test-mapping $(gettop)/sdk/carbonite/TEST_MAPPING:all`.

# crate dependency hierarchy

Crates must only depend on crates at a lower level of the hierarchy.
Specifically, crates on the same level must not depend on each other.

  * Layer 3: carbonite
  * Layer 2: carbonite-wrappers
  * Layer 1: carbonite-testing
  * Layer 0: carbonite-common carbonite-patches
