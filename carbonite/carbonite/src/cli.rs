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

//! Command line interface definition

use carbonite_common::{
    ApiLevel, Bug, BuildId, BuildTarget, Console, Context, ReleaseConfig, RunMode,
    SdkExtensionVersion,
};
use clap::{Args, Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(name = "carbonite")]
#[command(about = "CLI to finalize Android APIs", long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Args, Debug)]
pub struct ContextArgs {
    #[arg(long)]
    pub api_level: ApiLevel,

    #[arg(long)]
    pub sdk_ext_version: SdkExtensionVersion,

    #[arg(long)]
    pub release_config: ReleaseConfig,

    #[arg(long)]
    pub android_top: PathBuf,

    #[arg(long)]
    pub bug: Bug,
}

impl From<ContextArgs> for Context {
    fn from(args: ContextArgs) -> Self {
        Context {
            api_level: args.api_level,
            sdk_ext_version: args.sdk_ext_version,
            release_config: args.release_config,
            android_top: args.android_top,
            branch: "finalization".to_string(),
            bug: args.bug,
            console: Console {},
            mode: match option_env!("BUILD_NUMBER") {
                Some(value) => RunMode::BuildServer(value),
                None => RunMode::Local,
            },
        }
    }
}

#[derive(Subcommand, Debug)]
#[allow(clippy::enum_variant_names)]
pub enum Commands {
    FinalizeModuleSdks(FinalizeModuleSdksArgs),
    FinalizeResources(FinalizeResourcesArgs),
    FinalizePlatformSdk(FinalizePlatformSdkArgs),
    UpdateReleaseConfigs(UpdateReleaseConfigsArgs),
    PrepareBuildServer(PrepareBuildServerArgs),
    DownloadPatches(DownloadPatchesArgs),
    FormatPatches(FormatPatchesArgs),
}

#[derive(Args, Debug)]
pub struct FinalizeModuleSdksArgs {
    #[command(flatten)]
    pub context: ContextArgs,

    #[arg(long)]
    pub mainline_sdks_top: PathBuf,
}

#[derive(Args, Debug)]
pub struct FinalizeResourcesArgs {
    #[command(flatten)]
    pub context: ContextArgs,
}

#[derive(Args, Debug)]
pub struct FinalizePlatformSdkArgs {
    #[command(flatten)]
    pub context: ContextArgs,

    #[arg(long)]
    pub dist_dir: PathBuf,
}

#[derive(Args, Debug)]
pub struct UpdateReleaseConfigsArgs {
    #[command(flatten)]
    pub context: ContextArgs,
}

#[derive(Args, Debug)]
pub struct PrepareBuildServerArgs {
    #[command(flatten)]
    pub context: ContextArgs,
}

#[derive(Args, Debug)]
pub struct DownloadPatchesArgs {
    #[arg(long)]
    pub build_id: Option<BuildId>,

    // TODO: update the default_value once carbonite is running in CI
    #[arg(long, default_value = "finalize-release-configs")]
    pub build_target: BuildTarget,

    #[arg(long)]
    pub patch_dir: PathBuf,
}

#[derive(Args, Debug)]
pub struct FormatPatchesArgs {
    #[command(flatten)]
    pub context: ContextArgs,

    #[arg(long)]
    pub patch_dir: PathBuf,
}
