#!/bin/bash
#
# Copyright (C) 2026 The Android Open Source Project
#
# Licensed under the Apache License, Version 2.0 (the "License");
# you may not use this file except in compliance with the License.
# You may obtain a copy of the License at
#
#      http://www.apache.org/licenses/LICENSE-2.0
#
# Unless required by applicable law or agreed to in writing, software
# distributed under the License is distributed on an "AS IS" BASIS,
# WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
# See the License for the specific language governing permissions and
# limitations under the License.

set -e
cd $(readlink -f "$(dirname "${BASH_SOURCE[0]}")"/..)

section=""
on_exit() {
    local exit_code=$?
    if [ "$exit_code" -eq 0 ]; then
        echo -e "[\e[1;32m OK \e[0m]"
    else
        echo -e "\e[1;38m$section\e[0m: [\e[1;31mFAIL\e[0m]"
    fi
}

trap on_exit EXIT

# rustfmt
section="rustfmt"
rustfmt --check --config-path $ANDROID_BUILD_TOP/build/soong/scripts/rustfmt.toml $(fdfind -t f '\.rs$')

# clippy
section="clippy"
cargo clippy --all-targets -- -D warnings

# no copy-paste of file comments
section="file comments"
matches="$(rg -NI -t rust -e '^//!' | rg -v -e '^//!$' | sort | uniq -d)"
if [ "$matches" ]; then
    echo "duplicate file comments detected:"
    echo "$matches"
    exit 1
fi

# no FIXMEs
section="FIXMEs"
matches="$(rg --glob '!scripts' -lF -e FIXME || true)"
if [ "$matches" ]; then
    echo "FIXMEs detected:"
    echo "$matches"
    exit 1
fi

# commit message
section="commit message"
matches="$(git show -s | rg -e 'Test:' || true)"
if [ -z "$matches" ]; then
    echo "commit message: missing 'Test:'"
    exit 1
fi
matches="$(git show -s | rg -e 'Bug:' || true)"
if [ -z "$matches" ]; then
    echo "commit message: missing 'Bug:'"
    exit 1
fi
