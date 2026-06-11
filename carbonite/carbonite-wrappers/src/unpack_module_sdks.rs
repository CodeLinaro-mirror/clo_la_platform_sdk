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

//! Wrappers around `unpack-module-sdks`

use carbonite_common::{Context, Error};
use std::path::Path;

use crate::{NO_INPUT, NO_OUTPUT, fork_and_exec};

/// Populate prebuilts/sdk/extensions/$version by unpacking (parts of) the artifacts from a
/// mainline_modules_sdks.sh build
pub fn unpack_module_sdks<P: AsRef<Path>>(
    ctx: &Context,
    mainline_sdks_top: P,
) -> Result<(), Error> {
    let Some(mainline_sdks_top) = mainline_sdks_top.as_ref().to_str() else {
        return Err(Error::BadArgument("failed to convert mainline-sdks-top to &str".to_string()));
    };
    let Some(android_top) = ctx.android_top.to_str() else {
        return Err(Error::BadArgument("failed to convert android-top to &str".to_string()));
    };
    let api_level = &ctx.api_level.to_string();
    let sdk_ext_version = &ctx.sdk_ext_version.to_string();
    let argv = vec![
        "unpack-module-sdks",
        "--mainline-sdks-top",
        mainline_sdks_top,
        "--android-top",
        android_top,
        "--sdk-version",
        api_level,
        "--sdk-ext-version",
        sdk_ext_version,
    ];
    fork_and_exec(&ctx.console, &ctx.android_top, &argv, NO_INPUT, NO_OUTPUT)
}
