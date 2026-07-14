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

//! The update-release-configs node of the finalization graph

use anyhow::Result;
use carbonite_common::{Context, ReleaseConfig};
use carbonite_patches::{BUNDLED_PATCHES, WhenToApply};
use carbonite_wrappers::{
    gen_sdk, git_apply_patches, git_commit, git_commit_format, set_build_flags, soong,
};

pub fn run(ctx: &Context) -> Result<()> {
    // apply bundled patches
    for patch in BUNDLED_PATCHES.iter().filter(|patch| {
        if ctx.api_level.is_major() { true } else { patch.when != WhenToApply::OnlyMajor }
    }) {
        git_apply_patches(ctx, patch.project, patch.contents)?;
    }

    // update SdkExtensions database (must be done in conjunction with updating
    // RELEASE_PLATFORM_SDK_EXTENSION_VERSION)
    let commit_msg = git_commit_format!(
        r#"
        Add new SDK extension version {}

        Finalized as part of Android {}.
        Artifacts imported from {}.

        Bug: {}
        Test: N/A
        Flag: NONE platform SDK finalization
"#,
        ctx.sdk_ext_version,
        ctx.api_level,
        &ctx.build_url(),
        ctx.bug
    );
    soong(ctx, &["gen_sdk"])?;
    gen_sdk(ctx)?;
    git_commit(ctx, "packages/modules/SdkExtensions", &commit_msg)?;

    // update build flags
    let mut projects = set_build_flags(
        ctx,
        &[
            ("RELEASE_PLATFORM_SDK_VERSION_FULL", &ctx.api_level.to_string()),
            ("RELEASE_PLATFORM_SDK_EXTENSION_VERSION", &ctx.sdk_ext_version.to_string()),
            ("RELEASE_PLATFORM_BASE_SDK_EXTENSION_VERSION", &ctx.sdk_ext_version.to_string()),
            ("RELEASE_PLATFORM_VERSION_ALL_CODENAMES", "REL"),
            ("RELEASE_PLATFORM_VERSION_CODENAME", "REL"),
            ("RELEASE_PLATFORM_VERSION_ALL_PREVIEW_CODENAMES", "REL"),
            ("RELEASE_PLATFORM_PREVIEW_SDK_INT", "0"),
        ],
    )?;
    for release_config in ["trunk", "trunk_staging"].map(|s| ReleaseConfig(s.to_string())) {
        let dummy_ctx = Context { release_config, ..ctx.dummy_clone() };
        projects.extend(set_build_flags(
            &dummy_ctx,
            &[
                ("RELEASE_PLATFORM_SDK_VERSION_FULL", &ctx.api_level.to_string()),
                ("RELEASE_PLATFORM_SDK_EXTENSION_VERSION", &ctx.sdk_ext_version.to_string()),
                ("RELEASE_PLATFORM_BASE_SDK_EXTENSION_VERSION", &ctx.sdk_ext_version.to_string()),
            ],
        )?);
    }
    for project in projects {
        let commit_msg = git_commit_format!(
            r#"
            Update build flags for Android {}

            Finalized as part of Android {}.
            Artifacts imported from {}.

            Bug: {}
            Test: N/A
    "#,
            ctx.api_level,
            ctx.api_level,
            &ctx.build_url(),
            ctx.bug
        );
        git_commit(ctx, project, &commit_msg)?;
    }

    Ok(())
}
