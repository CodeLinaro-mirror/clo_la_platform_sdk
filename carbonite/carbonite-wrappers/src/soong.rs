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

//! Wrappers around `soong`

use carbonite_common::{Context, Error, context::RunMode};

use crate::{NO_INPUT, NO_OUTPUT, fork_and_exec};

/// Build one or more soong targets. The build will be performed as if lunch
/// `sdk-$ctx.release_config-userdebug` has been run before calling soong.
pub fn soong(ctx: &Context, targets: &[&str]) -> Result<(), Error> {
    match ctx.mode {
        RunMode::Testing => {
            fake_soong(targets);
            Ok(())
        }
        RunMode::Local | RunMode::BuildServer(_) => real_soong(ctx, targets),
    }
}

fn real_soong(ctx: &Context, targets: &[&str]) -> Result<(), Error> {
    let target_release = format!("TARGET_RELEASE={}", ctx.release_config.0);
    let mut argv = vec![
        "build/soong/soong_ui.bash",
        "--make-mode",
        "TARGET_PRODUCT=sdk",
        &target_release,
        "TARGET_BUILD_VARIANT=userdebug",
    ];
    argv.extend(targets);
    fork_and_exec(&ctx.console, &ctx.android_top, &argv, NO_INPUT, NO_OUTPUT)
}

fn fake_soong(targets: &[&str]) {
    for target in targets {
        match *target {
            "unpack-module-sdks" => {}
            _ => panic!("no fake soong rule for `{}`", target),
        }
    }
}
