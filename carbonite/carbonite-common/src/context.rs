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

//! Common configuration for the current invocation of carbonite

use std::path::PathBuf;

use crate::{ApiLevel, Bug, Console, ReleaseConfig, SdkExtensionVersion};

/// The environment carbonite is currently running in
#[derive(Debug, PartialEq, Clone)]
pub enum RunMode {
    /// carbonite is running in unit test mode
    Testing,

    /// carbonite is running as usual, (locally)
    Local,

    /// carbonite is running as usual (on a build server)
    BuildServer(&'static str),
}

/// Command line flags and other config data valid for the current invocation of carbonite
#[derive(Debug)]
pub struct Context {
    /// The ApiLevel to finalize (or re-finalize), e.g. "37.1"
    pub api_level: ApiLevel,

    /// The SDK extensions version to finalize (or re-finalize), e.g. "23"
    pub sdk_ext_version: SdkExtensionVersion,

    /// The release config used to determine which APIs to finalize
    ///
    /// The APIs to finalize are the ones that are not already finalized in a previous release, and
    /// whose API flags (aconfig flags used with @FlaggedApi annotations) are read-only and enabled
    /// in this release config.
    pub release_config: ReleaseConfig,

    /// The path to the root of the Android tree. Either relative to the directory carbonite is
    /// running in, or an absolute path.
    pub android_top: PathBuf,

    /// Which git branch to use when committing changes to the Android tree
    pub branch: String,

    /// The bug to track the finalization work
    pub bug: Bug,

    /// Wrapper around stdout and stderr
    pub console: Console,

    /// The mode carbonite is currently running in. Used to tweak the behaviour; these tweaks should
    /// be kept at an absolute minimum
    pub mode: RunMode,
}

impl Context {
    /// Create a clone of this Context that is disconnected from the console
    pub fn dummy_clone(&self) -> Context {
        Context {
            api_level: self.api_level.clone(),
            sdk_ext_version: self.sdk_ext_version.clone(),
            release_config: self.release_config.clone(),
            android_top: self.android_top.clone(),
            branch: self.branch.clone(),
            bug: self.bug.clone(),
            console: Console {}, // TODO: use a "/dev/null console" once Console becomes more mature
            mode: self.mode.clone(),
        }
    }

    /// Get the URL to the current build
    ///
    /// Suitable for including in git commit messages.
    pub fn build_url(&self) -> String {
        match self.mode {
            RunMode::Testing => "test build".to_string(),
            RunMode::Local => "local build".to_string(),
            RunMode::BuildServer(id) => format!("ab/{id}"),
        }
    }
}
