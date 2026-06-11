#!/bin/bash
# Intercept rustc calls to silence warnings for the 'zip' crate.

RUSTC="$1"
shift

is_target_crate=0
prev_arg=""
for arg in "$@"; do
    if [ "$prev_arg" = "--crate-name" ] && [ "$arg" = "zip" ]; then
        is_target_crate=1
        break
    fi
    prev_arg="$arg"
done

if [ $is_target_crate -eq 1 ]; then
    exec "$RUSTC" "$@" --cap-lints=allow
else
    exec "$RUSTC" "$@"
fi
