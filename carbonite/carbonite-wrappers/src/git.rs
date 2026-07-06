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

//! Wrappers around `git`

use std::path::Path;

use carbonite_common::{Context, Error, RunMode};

use crate::{NO_INPUT, NO_OUTPUT, fork_and_exec};

/// Format a git commit message.
///
/// Will remove leading and trailing whitespace from the entire message, and for each line, remove
/// the shortest common leading whitespace.
#[macro_export]
macro_rules! git_commit_format {
    ($fmt:expr $(, $args:expr)* $(,)?) => {{
        let formatted = format!($fmt, $($args),*);
        $crate::strip_common_indentation(&formatted)
    }};
}

/// Remove shortest leading whitespace from each line.
pub fn strip_common_indentation(input: &str) -> String {
    let lines: Vec<&str> = input.lines().collect();

    let min_indent = lines
        .iter()
        .filter(|line| !line.trim().is_empty()) // ignore blank lines
        .map(|line| line.len() - line.trim_start().len())
        .min()
        .unwrap_or(0);

    let result: Vec<String> = lines
        .into_iter()
        .map(|line| {
            if line.len() >= min_indent {
                line[min_indent..].to_string()
            } else {
                line.trim_start().to_string()
            }
        })
        .collect();

    result.join("\n").trim().to_string()
}

/// Create a git commit.
///
/// Will add all modified and new files in the project to the commit. Will switch to `ctx.branch`
/// first, creating it if it does not already exist.
pub fn git_commit<P: AsRef<Path>>(
    ctx: &Context,
    project: P,
    commit_msg: &str,
) -> Result<(), Error> {
    let cwd = ctx.android_top.join(project);
    check_is_inside_work_tree(ctx, &cwd)?;

    let mut output = vec![];
    fork_and_exec(&ctx.console, &cwd, &argv(ctx, &["branch"]), NO_INPUT, Some(&mut output))?;
    let output = String::from_utf8(output).map_err(|_| Error::ChildNonUtf8)?;
    let lines: Vec<_> = output.lines().collect();

    if lines.contains(&format!("* {}", ctx.branch).as_ref()) {
        // already on the right branch, nothing to do
    } else if lines.contains(&format!("  {}", ctx.branch).as_ref()) {
        fork_and_exec(
            &ctx.console,
            &cwd,
            &argv(ctx, &["checkout", &ctx.branch]),
            NO_INPUT,
            NO_OUTPUT,
        )?;
    } else {
        fork_and_exec(
            &ctx.console,
            &cwd,
            &argv(ctx, &["checkout", "-b", &ctx.branch]),
            NO_INPUT,
            NO_OUTPUT,
        )?;
    }

    fork_and_exec(&ctx.console, &cwd, &argv(ctx, &["add", "."]), NO_INPUT, NO_OUTPUT)?;

    fork_and_exec(
        &ctx.console,
        &cwd,
        &argv(ctx, &["commit", "--file=-"]),
        Some(commit_msg.as_bytes()),
        NO_OUTPUT,
    )?;

    Ok(())
}

/// Reset and clean a git project of modified and unknown files.
///
/// Wrapper around `git reset --hard` and `git clean --fd`.
#[allow(dead_code)]
pub fn git_reset_and_clean<P: AsRef<Path>>(ctx: &Context, project: P) -> Result<(), Error> {
    let cwd = ctx.android_top.join(project);
    check_is_inside_work_tree(ctx, &cwd)?;
    fork_and_exec(&ctx.console, &cwd, &argv(ctx, &["reset", "--hard"]), NO_INPUT, NO_OUTPUT)?;
    fork_and_exec(&ctx.console, &cwd, &argv(ctx, &["clean", "--force", "-d"]), NO_INPUT, NO_OUTPUT)
}

fn argv<'a>(ctx: &Context, args: &'a [&'a str]) -> Vec<&'a str> {
    let mut v = match ctx.mode {
        RunMode::Local => vec!["git"],
        RunMode::Testing | RunMode::BuildServer(_) => vec![
            "git",
            "-c",
            "init.defaultBranch=main",
            "-c",
            "user.email=buildbot@google.com",
            "-c",
            "user.name=BuildBot",
        ],
    };
    v.extend(args.iter().copied());
    v
}

fn check_is_inside_work_tree<P: AsRef<Path>>(ctx: &Context, path: P) -> Result<(), Error> {
    fork_and_exec(
        &ctx.console,
        &path,
        &argv(ctx, &["rev-parse", "--is-inside-work-tree"]),
        NO_INPUT,
        NO_OUTPUT,
    )
    .map_err(|_| Error::NotAGitProject(path.as_ref().to_string_lossy().to_string()))
}

#[cfg(test)]
mod tests {
    use std::fs;

    use carbonite_testing::dummy_context;

    use super::*;

    #[test]
    fn test_git_commit() {
        let root = tempfile::tempdir().unwrap();
        let ctx = dummy_context(root.path());
        fork_and_exec(&ctx.console, &root, &argv(&ctx, &["init"]), NO_INPUT, NO_OUTPUT).unwrap();
        fork_and_exec(
            &ctx.console,
            &root,
            &argv(&ctx, &["commit", "--allow-empty", "--message=Empty commit"]),
            NO_INPUT,
            NO_OUTPUT,
        )
        .unwrap();

        fs::write(root.path().join("a.txt"), "hello").unwrap();
        git_commit(&ctx, ".", "the commit message").unwrap();

        assert!(std::fs::exists(root.path().join(".git")).unwrap());
        let mut output = vec![];
        fork_and_exec(&ctx.console, &root, &argv(&ctx, &["branch"]), NO_INPUT, Some(&mut output))
            .unwrap();
        let expected = b"* finalization\n";
        assert!(output.windows(expected.len()).any(|w| w == expected));
    }

    #[test]
    fn test_git_reset_and_clean() {
        // setup git dir
        let root = tempfile::tempdir().unwrap();
        let ctx = dummy_context(root.path());
        fork_and_exec(&ctx.console, &root, &argv(&ctx, &["init"]), NO_INPUT, NO_OUTPUT).unwrap();
        fs::write(root.path().join("a.txt"), "hello").unwrap();
        fork_and_exec(&ctx.console, &root, &argv(&ctx, &["add", "a.txt"]), NO_INPUT, NO_OUTPUT)
            .unwrap();
        fork_and_exec(
            &ctx.console,
            &root,
            &argv(&ctx, &["commit", "--message=Initial commit"]),
            NO_INPUT,
            NO_OUTPUT,
        )
        .unwrap();

        // modify files
        fs::write(root.path().join("a.txt"), "modified").unwrap();
        fs::write(root.path().join("b.txt"), "added").unwrap();
        let mut output = vec![];
        fork_and_exec(
            &ctx.console,
            &root,
            &argv(&ctx, &["status", "--short"]),
            NO_INPUT,
            Some(&mut output),
        )
        .unwrap();
        let output = String::from_utf8(output).unwrap();
        assert_eq!(output, " M a.txt\n?? b.txt\n");

        // throw away modifications
        git_reset_and_clean(&ctx, root.path()).unwrap();
        let mut output = vec![];
        fork_and_exec(
            &ctx.console,
            &root,
            &argv(&ctx, &["status", "--short"]),
            NO_INPUT,
            Some(&mut output),
        )
        .unwrap();
        let output = String::from_utf8(output).unwrap();
        assert_eq!(output, "");
    }
}
