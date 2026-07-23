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

//! Download patches from build server created by running `carbonite` on the server

use anyhow::{Result, ensure};
use carbonite_common::{BuildId, BuildTarget, Console};
use carbonite_wrappers::{fetch_artifact, latest_successful_build};
use std::{fs, path::Path};

pub fn run<P: AsRef<Path>>(
    console: &Console,
    patch_dir: P,
    build_id: Option<BuildId>,
    build_target: BuildTarget,
) -> Result<()> {
    ensure!(
        !fs::exists(patch_dir.as_ref())?,
        "patch dir '{}' exist (and this command would overwrite it)",
        patch_dir.as_ref().display()
    );
    let build_id = match build_id {
        Some(id) => id,
        None => latest_successful_build(console, build_target.clone())?,
    };
    fetch_artifact(console, patch_dir, build_id, build_target)?;
    Ok(())
}
