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

use std::fmt::Display;
use std::str::FromStr;

pub use console::Console;
pub use context::{Context, RunMode};
pub use error::Error;
pub use versions::ApiLevel;
pub use versions::SdkExtensionVersion;

/// The name of a release config. Can be a real release config (e.g. "cp3a") or an alias (e.g.
/// "next")
#[derive(Debug)]
pub struct ReleaseConfig(pub String);

/// A buganizer bug. Represents the $number part of b/$number.
#[derive(Debug)]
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

/// Add two numbers. Dummy function while landing the project scaffolding.
pub fn add(left: usize, right: usize) -> usize {
    left + right
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }
}
