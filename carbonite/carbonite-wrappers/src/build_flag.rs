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

//! Wrappers around `build-flag`

use std::{
    collections::HashSet,
    path::{Path, PathBuf},
    sync::LazyLock,
    thread,
};

use carbonite_common::{Context, Error};
use regex::Regex;

use crate::{NO_INPUT, fork_and_exec, git_reset_and_clean};

/// Call build_flag to look up the value of a given build flag in the release config set in Context
pub fn get_build_flag(ctx: &Context, flag: &str) -> Result<String, Error> {
    let mut output = vec![];
    fork_and_exec(
        &ctx.console,
        &ctx.android_top,
        &["build-flag", "--quiet", &format!("--release={}", ctx.release_config.0), "get", flag],
        NO_INPUT,
        Some(&mut output),
    )?;
    let s = String::from_utf8(output).map_err(|_| Error::ChildNonUtf8)?;
    Ok(s.trim().to_string())
}

/// Call build_flag to set the values of one or more flags
///
/// Returns the projects (relative to `ctx.android_top`) to the projects that were modified
pub fn set_build_flags(
    ctx: &Context,
    flags_and_values: &[(&str, &str)],
) -> Result<HashSet<String>, Error> {
    set_build_flags_internal(ctx, flags_and_values)
}

/// Call build_flag to set the values of one or more flags; returns a struct that when dropped will
/// reset the flag values
pub fn set_build_flags_temporarily(
    ctx: &Context,
    flags_and_values: &[(&str, &str)],
) -> Result<TemporaryFlagGuard, Error> {
    let paths = set_build_flags_internal(ctx, flags_and_values)?;
    let dummy_ctx = ctx.dummy_clone();
    Ok(TemporaryFlagGuard { ctx: dummy_ctx, paths })
}

#[must_use]
pub struct TemporaryFlagGuard {
    ctx: Context,
    paths: HashSet<String>,
}

impl Drop for TemporaryFlagGuard {
    fn drop(&mut self) {
        for path in self.paths.iter() {
            let error_msg = format!("failed to reset flag: {path}");
            if let Err(e) = git_reset_and_clean(&self.ctx, path) {
                // Drop should not panic if there is already an ongoing panic
                // see https://doc.rust-lang.org/std/ops/trait.Drop.html#panics
                if thread::panicking() {
                    eprintln!("{error_msg}: {e}");
                } else {
                    panic!("{error_msg}: {e}");
                }
            }
        }
    }
}

/// Set the value of the given flags. `flags_and_values` is an array of (flag, value) pairs.
///
/// Returns the projects (relative to `ctx.android_top`) to the projects that were modified
fn set_build_flags_internal(
    ctx: &Context,
    flags_and_values: &[(&str, &str)],
) -> Result<HashSet<String>, Error> {
    if flags_and_values.is_empty() {
        return Err(Error::BadArgument("flags_and_values: empty".to_string()));
    }

    let mut argv = vec![
        "build-flag".to_string(),
        "--quiet".to_string(),
        format!("--release={}", ctx.release_config.0),
        "set".to_string(),
    ];
    argv.extend(flags_and_values.iter().map(|(flag, value)| format!("{flag}={value}")));
    let argv: Vec<_> = argv.iter().map(|s| s.as_str()).collect();
    let mut output = vec![];
    fork_and_exec(&ctx.console, &ctx.android_top, &argv, NO_INPUT, Some(&mut output))?;
    let output = String::from_utf8(output).map_err(|_| Error::ChildNonUtf8)?;

    // `build-flags` output contains ANSI escape codes that don't play nice with regex
    let output = strip_ansi_escape_codes(&output);
    static REGEX: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?ms)^Added/Updated: (.*)$").unwrap());
    let caps = REGEX
        .captures(&output)
        .ok_or(Error::ChildMissingExpectedOutput(r"Added/Updated: ...".to_string()))?;
    let paths: Vec<_> = caps[1].split_whitespace().map(|s| s.to_string()).collect();

    let mut projects = HashSet::new();
    for mut path in paths.into_iter().map(PathBuf::from) {
        path.pop();
        let path = ctx.android_top.join(path);
        let mut output = vec![];
        fork_and_exec(
            &ctx.console,
            path,
            &["git", "rev-parse", "--show-toplevel"],
            NO_INPUT,
            Some(&mut output),
        )?;

        let project = String::from_utf8(output).map_err(|_| Error::ChildNonUtf8)?;
        let project = Path::new(&project);
        let project = project
            .strip_prefix(&ctx.android_top)
            .expect("project path begins with android_top")
            .to_string_lossy()
            .trim()
            .to_string();
        projects.insert(project);
    }

    Ok(projects)
}

fn strip_ansi_escape_codes(input: &str) -> String {
    let mut result = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();

    while let Some(c) = chars.next() {
        // \x1b is the ESC character
        if c == '\x1b' && chars.peek() == Some(&'[') {
            chars.next();
            // Skip everything until we hit a terminating letter (a-z, A-Z)
            while let Some(&next_c) = chars.peek() {
                chars.next();
                if next_c.is_ascii_alphabetic() {
                    break;
                }
            }
        } else {
            result.push(c);
        }
    }
    result
}
