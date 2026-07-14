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

//! The finalize-platform-sdk node of the finalization graph

use std::path::Path;

use anyhow::{Context as _, Result};
use carbonite_common::Context;
use carbonite_wrappers::{
    git_commit, git_commit_format, set_build_flags_temporarily, soong, unpack_platform_sdk,
};

pub fn run<P: AsRef<Path>>(ctx: &Context, dist_dir: P) -> Result<()> {
    let commit_msg = git_commit_format!(
        r#"
    Finalize platform SDK for Android {}

    Finalized as part of Android {}.
    Artifacts imported from {}.

    Bug: {}
    Test: N/A
    "#,
        ctx.api_level,
        ctx.api_level,
        &ctx.build_url(),
        ctx.bug,
    );

    {
        let _guard = set_build_flags_temporarily(
            ctx,
            &[
                ("RELEASE_PLATFORM_PROSPECTIVE_SDK_VERSION_FULL", &ctx.api_level.to_string()),
                ("RELEASE_PLATFORM_SDK_EXTENSION_VERSION", &ctx.sdk_ext_version.to_string()),
            ],
        )?;
        soong(ctx, &["sdk", "sdk_repo", "dist"])?;
    }
    soong(ctx, &["unpack-platform-sdk"])?;
    unpack_platform_sdk(ctx, dist_dir).context("failed to unpack platform sdk")?;
    git_commit(ctx, "prebuilts/sdk", &commit_msg)?;

    Ok(())
}
