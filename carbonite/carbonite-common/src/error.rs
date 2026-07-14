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

//! carbonite errors

use thiserror::Error;

/// Errors returned by the various carbonite crates.
#[derive(Error, Debug)]
pub enum Error {
    /// One of the arguments passed in to the function is incorrect.
    #[error("bad argument: {0}")]
    BadArgument(String),

    /// Failed to fork-and-execute the given child process.
    #[error("failed to exec child process: `{2}` in {1} ({0})")]
    ChildExec(std::io::Error, String, String),

    /// The child process returned a non-zero value, indicating failure.
    #[error("child process returned non-zero value: ({0})")]
    ChildNonZero(String),

    /// Failed to convert the output from the child process to utf-8.
    #[error("non-utf8 data")]
    ChildNonUtf8,

    /// Child output did not contain expected data.
    #[error("child output did not contain expected data: {0}")]
    ChildMissingExpectedOutput(String),

    /// Tried to run a git command outside a git project.
    #[error("Not a git project: {0}")]
    NotAGitProject(String),

    /// A standard I/O error.
    #[error(transparent)]
    Io(#[from] std::io::Error),
}
