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
mod download_patches;
mod finalize_module_sdks;
mod finalize_platform_sdk;
mod finalize_resources;
mod format_patches;
mod prepare_build_server;
mod update_release_configs;

use anyhow::Result;
use carbonite_common::{Console, Context};
use clap::Parser;

fn main() -> Result<()> {
    let args = cli::Cli::parse();

    match args.command {
        cli::Commands::FinalizeModuleSdks(args) => {
            let ctx = Context::from(args.context);
            finalize_module_sdks::run(&ctx, args.mainline_sdks_top)?;
        }
        cli::Commands::FinalizeResources(args) => {
            let ctx = Context::from(args.context);
            finalize_resources::run(&ctx)?;
        }
        cli::Commands::FinalizePlatformSdk(args) => {
            let ctx = Context::from(args.context);
            finalize_platform_sdk::run(&ctx, args.dist_dir)?;
        }
        cli::Commands::UpdateReleaseConfigs(args) => {
            let ctx = Context::from(args.context);
            update_release_configs::run(&ctx)?;
        }
        cli::Commands::PrepareBuildServer(args) => {
            let ctx = Context::from(args.context);
            prepare_build_server::run(&ctx)?;
        }
        cli::Commands::DownloadPatches(args) => {
            let console = Console {};
            download_patches::run(&console, args.patch_dir, args.build_id, args.build_target)?;
        }
        cli::Commands::FormatPatches(args) => {
            let ctx = Context::from(args.context);
            format_patches::run(&ctx, args.patch_dir)?;
        }
    }

    Ok(())
}
