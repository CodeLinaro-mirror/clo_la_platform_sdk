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

//! Make necessary changes to the build server to allow creation of git commits
//!
//! carbonite will create git commits, but the build servers use read only git worktrees. This file
//! adds logic gain write access by changing the projects carbonite will touch to use regular .git
//! directories instead. This approach has been approved by the build team.

use anyhow::{Result, ensure};
use carbonite_common::{Context, RunMode};
use carbonite_patches::BUNDLED_PATCHES;
use carbonite_wrappers::git_worktree_to_git_dir;
use std::collections::HashSet;

pub fn run(ctx: &Context) -> Result<()> {
    ensure!(matches!(ctx.mode, RunMode::BuildServer(_)), "only run this command on build servers");
    let mut modified_projects = HashSet::from([
        "build/release",
        "frameworks/base",
        "packages/modules/SdkExtensions",
        "prebuilts/sdk",
        "vendor/google_shared/build/release",
    ]);
    modified_projects.extend(BUNDLED_PATCHES.iter().map(|x| x.project));
    for project in modified_projects.into_iter() {
        git_worktree_to_git_dir(ctx, project)?;
    }
    Ok(())
}
