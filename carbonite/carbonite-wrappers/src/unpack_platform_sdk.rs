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

//! Wrappers around `unpack-platform-sdk`

use carbonite_common::{Context, Error};
use std::path::Path;

use crate::{NO_INPUT, NO_OUTPUT, fork_and_exec};

/// Populate prebuilts/sdk/$major.$minor by unpacking (parts of) the artifacts from an `sdk sdk_repo
/// dist` build
pub fn unpack_platform_sdk<P: AsRef<Path>>(ctx: &Context, dist_dir: P) -> Result<(), Error> {
    let Some(dist_dir) = dist_dir.as_ref().to_str() else {
        return Err(Error::BadArgument("failed to convert dist-dir to &str".to_string()));
    };
    let Some(android_top) = ctx.android_top.to_str() else {
        return Err(Error::BadArgument("failed to convert android-top to &str".to_string()));
    };
    let api_level = &ctx.api_level.to_string();
    let argv = vec![
        "unpack-platform-sdk",
        "--dist-dir",
        dist_dir,
        "--android-top",
        android_top,
        "--version",
        api_level,
    ];
    fork_and_exec(&ctx.console, &ctx.android_top, &argv, NO_INPUT, NO_OUTPUT)
}
