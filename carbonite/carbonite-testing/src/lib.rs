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

//! Crate to make testing carbonite easier. Not to be used in production code.

use std::path::Path;

use carbonite_common::{Bug, Console, Context, ReleaseConfig, RunMode};

pub mod tempdir;

/// Create a Context for use with unit tests. Set the Android tree root to `root`.
pub fn dummy_context<P: AsRef<Path>>(root: P) -> Context {
    Context {
        api_level: "37.1".parse().unwrap(),
        sdk_ext_version: "23".parse().unwrap(),
        release_config: ReleaseConfig("next".to_string()),
        android_top: root.as_ref().to_path_buf(),
        console: Console {},
        branch: "finalization".to_string(),
        bug: Bug(1234),
        mode: RunMode::Testing,
    }
}
