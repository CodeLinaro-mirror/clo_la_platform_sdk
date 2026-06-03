// Copyright (C) 2026 The Android Open Source Project
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

//! Wrappers around `build-flag`

use carbonite_common::{Context, Error};

use crate::{NO_INPUT, fork_and_exec};

/// Call build_flag to look up the value of a given build flag in the release config set in Context
pub fn get_build_flag(ctx: &Context, flag: &str) -> Result<String, Error> {
    let mut output = vec![];
    fork_and_exec(
        &ctx.console,
        &ctx.android_top,
        &["build-flag", "--quiet", &format!("--release={}", ctx.release_config.0), "get", flag],
        NO_INPUT,
        Some(&mut output),
    )?;
    let s = String::from_utf8(output).map_err(|_| Error::ChildNonUtf8)?;
    Ok(s.trim().to_string())
}
