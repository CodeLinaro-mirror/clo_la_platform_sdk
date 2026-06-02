`carbonite` is a host side CLI tool used to finalize Android APIs

# Development

During development, verify that the code compiles via `cargo check`. Once it
does, verify that the tests pass via `cargo test`.

As the final step, verify that everything works in soong via `atest
--test-mapping $(gettop)/sdk/carbonite/TEST_MAPPING:all`.
