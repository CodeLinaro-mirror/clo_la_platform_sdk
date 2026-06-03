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

use carbonite_common::{
    ApiLevel, Bug, Console, Context, ReleaseConfig, RunMode, SdkExtensionVersion,
};
use carbonite_wrappers::{get_build_flag, soong};
use clap::Parser;

#[derive(Parser)]
#[command()]
struct Cli {
    #[arg(short, long)]
    config: Option<std::path::PathBuf>,
}

fn main() {
    // dummy values until we add support for command line arguments
    let ctx = Context {
        console: Console {},
        api_level: ApiLevel { major: 0, minor: 0 },
        sdk_ext_version: SdkExtensionVersion(0),
        release_config: ReleaseConfig("next".to_string()),
        android_top: ".".into(),
        branch: "finalization".to_string(),
        bug: Bug(1234),
        mode: RunMode::Local,
    };
    println!("{:?}", get_build_flag(&ctx, "RELEASE_PLATFORM_SDK_VERSION_FULL"));
    println!("{:?}", soong(&ctx, &["idmap2"]));
}
