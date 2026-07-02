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

//! CLI to finalize Android APIs

mod cli;
mod finalize_module_sdks;
mod finalize_resources;

use anyhow::Result;
use carbonite_common::{Console, Context, RunMode};
use clap::Parser;

fn main() -> Result<()> {
    let args = cli::Cli::parse();

    match args.command {
        cli::Commands::FinalizeModuleSdks(args) => {
            let ctx = Context {
                console: Console {},
                api_level: args.api_level,
                sdk_ext_version: args.sdk_ext_version,
                release_config: args.release_config,
                android_top: args.android_top,
                branch: "finalization".to_string(),
                bug: args.bug,
                mode: RunMode::Local,
            };
            finalize_module_sdks::run(&ctx, args.mainline_sdks_top)?;
        }
        cli::Commands::FinalizeResources(args) => {
            let ctx = Context {
                console: Console {},
                api_level: args.api_level,
                sdk_ext_version: args.sdk_ext_version,
                release_config: args.release_config,
                android_top: args.android_top,
                branch: "finalization".to_string(),
                bug: args.bug,
                mode: RunMode::Local,
            };
            finalize_resources::run(&ctx)?;
        }
    }

    Ok(())
}
