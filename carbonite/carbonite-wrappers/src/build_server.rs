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

//! Wrappers around commands to interact with the build server

use crate::{NO_INPUT, NO_OUTPUT, fork_and_exec};
use carbonite_common::{BuildId, BuildTarget, Console, Error};
use std::{fs, path::Path};

/// Call fetch_artifact to download carbonite generated patch files from a build server
pub fn fetch_artifact<P: AsRef<Path>>(
    console: &Console,
    patch_dir: P,
    build_id: BuildId,
    build_target: BuildTarget,
) -> Result<(), Error> {
    let tempdir = tempfile::tempdir()?;
    fork_and_exec(
        console,
        &tempdir,
        &[
            "/google/bin/releases/android/fetch_artifact/fetch_artifact.par",
            "--parallelism",
            "8",
            "--preserve_directory_structure",
            "--bid",
            &build_id.0.to_string(),
            "--target",
            &build_target.0,
            "patches/**/*",
        ],
        NO_INPUT,
        NO_OUTPUT,
    )?;
    fs::rename(tempdir.path().join("patches"), patch_dir.as_ref())?;
    Ok(())
}

/// Call ab.par to find the latest successful build of `build_target` on the CI branch
pub fn latest_successful_build(
    console: &Console,
    build_target: BuildTarget,
) -> Result<BuildId, Error> {
    let mut output = vec![];
    fork_and_exec(
        console,
        ".",
        &[
            "/google/bin/releases/android/ab/ab.par",
            "green_cl",
            "--branch",
            "git_main-sdk_finalization-release",
            "--target",
            &build_target.0,
            "--custom_raw_format={o[buildId]}",
        ],
        NO_INPUT,
        Some(&mut output),
    )?;
    let output = String::from_utf8(output).map_err(|_| Error::ChildNonUtf8)?;
    let id = output
        .trim()
        .parse()
        .map_err(|_| Error::ChildMissingExpectedOutput("valid usize".to_string()))?;
    Ok(BuildId(id))
}
