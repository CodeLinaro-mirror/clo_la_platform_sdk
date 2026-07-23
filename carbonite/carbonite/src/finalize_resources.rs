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

//! The finalize-resources node of the finalization graph

use anyhow::Result;
use carbonite_common::Context;
use carbonite_wrappers::{finalize_res, git_commit, git_commit_format, git_reset_and_clean, soong};

pub fn run(ctx: &Context) -> Result<()> {
    let commit_msg = git_commit_format!(
        r#"
    Finalize resources for Android {}

    Finalized as part of Android {}.
    Artifacts imported from {}.

    RESOURCES_FINALIZATION

    Bug: {}
    Test: N/A
    Flag: NONE platform SDK finalization
    "#,
        ctx.api_level,
        ctx.api_level,
        &ctx.build_url(),
        ctx.bug,
    );

    soong(ctx, &["finalize_res"])?;
    let n = finalize_res(ctx)?;
    if n == 0 {
        git_reset_and_clean(ctx, "frameworks/base")?;
    } else {
        soong(ctx, &["update-api"])?;
        git_commit(ctx, "frameworks/base", &commit_msg)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    // TODO: add test_run when finalize_res has been rewritten; today it implicitly relies on
    // all_aconfig_declarations and mocking that isn't worth it
}
