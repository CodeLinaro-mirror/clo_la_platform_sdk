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

//! Common functionality shared across the other carbonite crates. Must not depend on any carbonite
//! crate itself.

pub mod console;
pub mod context;
pub mod error;
pub mod versions;

use std::convert::Infallible;
use std::fmt::Display;
use std::str::FromStr;

pub use console::Console;
pub use context::{Context, RunMode};
pub use error::Error;
pub use versions::ApiLevel;
pub use versions::SdkExtensionVersion;

/// The name of a release config. Can be a real release config (e.g. "cp3a") or an alias (e.g.
/// "next")
#[derive(Debug, Clone)]
pub struct ReleaseConfig(pub String);

impl std::str::FromStr for ReleaseConfig {
    type Err = std::convert::Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(ReleaseConfig(s.to_string()))
    }
}

/// A buganizer bug. Represents the $number part of b/$number.
#[derive(Debug, Clone)]
pub struct Bug(pub u32);

impl FromStr for Bug {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        s.parse::<u32>().map(Bug).map_err(|e| format!("Invalid bug number '{}': {}", s, e))
    }
}

impl Display for Bug {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// A build server job. Each job contains multiple build targets.
#[derive(Debug, Clone)]
pub struct BuildId(pub usize);

impl FromStr for BuildId {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let value = s.parse::<usize>().map_err(|_| format!("invalid BuildId '{}'", s))?;
        Ok(BuildId(value))
    }
}

/// The build target of a build server job.
#[derive(Debug, Clone)]
pub struct BuildTarget(pub String);

impl FromStr for BuildTarget {
    type Err = Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(BuildTarget(s.to_string()))
    }
}
