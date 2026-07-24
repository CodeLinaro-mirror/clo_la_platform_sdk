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

use std::{io::Read, path::Path};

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
    switch_to_topic_branch(ctx, &cwd)?;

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
pub fn git_reset_and_clean<P: AsRef<Path>>(ctx: &Context, project: P) -> Result<(), Error> {
    let cwd = ctx.android_top.join(project);
    check_is_inside_work_tree(ctx, &cwd)?;
    fork_and_exec(&ctx.console, &cwd, &argv(ctx, &["reset", "--hard"]), NO_INPUT, NO_OUTPUT)?;
    fork_and_exec(&ctx.console, &cwd, &argv(ctx, &["clean", "--force", "-d"]), NO_INPUT, NO_OUTPUT)
}

/// Apply one or more patches in a git project. Will create and switch to `ctx.branch` if needed.
pub fn git_apply_patch<P: AsRef<Path>, R: Read + Copy>(
    ctx: &Context,
    project: P,
    patch: R,
) -> Result<(), Error> {
    let cwd = ctx.android_top.join(project);
    check_is_inside_work_tree(ctx, &cwd)?;
    switch_to_topic_branch(ctx, &cwd)?;

    if fork_and_exec(&ctx.console, &cwd, &argv(ctx, &["apply", "--check"]), Some(patch), NO_OUTPUT)
        .is_err()
        && is_patch_already_applied(ctx, &cwd, patch)?
    {
        return Ok(());
    }

    fork_and_exec(
        &ctx.console,
        &cwd,
        &argv(ctx, &["am", "--whitespace=nowarn"]),
        Some(patch),
        NO_OUTPUT,
    )?;

    Ok(())
}

/// Replace a .git worktree file with a .git directory. Any git history will be lost.
///
/// Intended to only be used on build servers.
pub fn git_worktree_to_git_dir<P: AsRef<Path>>(ctx: &Context, project: P) -> Result<(), Error> {
    let cwd = ctx.android_top.join(project);
    check_is_inside_work_tree(ctx, &cwd)?;

    // .git is a regular file on build servers (which use git worktrees)
    fork_and_exec(&ctx.console, &cwd, &["rm", ".git"], NO_INPUT, NO_OUTPUT)?;
    fork_and_exec(&ctx.console, &cwd, &argv(ctx, &["init"]), NO_INPUT, NO_OUTPUT)?;
    fork_and_exec(&ctx.console, &cwd, &argv(ctx, &["add", "."]), NO_INPUT, NO_OUTPUT)?;
    fork_and_exec(
        &ctx.console,
        &cwd,
        &argv(ctx, &["commit", "--quiet", "--allow-empty", "-m", "base commit"]),
        NO_INPUT,
        NO_OUTPUT,
    )?;
    fork_and_exec(&ctx.console, &cwd, &argv(ctx, &["tag", "goog/main"]), NO_INPUT, NO_OUTPUT)?;

    Ok(())
}

/// Create patch files from commits in the range `ctx.branch ^goog/main`.
///
/// Will do nothing if `ctx.branch` does not exist in this git directory or if the range
/// `ctx.branch ^goog/main` is empty.
///
/// Will create the `output_dir` directory if it does not exist.
///
/// Returns the number of patch files generated.
pub fn git_format_patches<P: AsRef<Path>, Q: AsRef<Path>>(
    ctx: &Context,
    project: P,
    output_dir: Q,
) -> Result<usize, Error> {
    let cwd = ctx.android_top.join(project);
    check_is_inside_work_tree(ctx, &cwd)?;

    // nothing to do if ctx.branch does not exist
    let result = fork_and_exec(
        &ctx.console,
        &cwd,
        &argv(ctx, &["rev-parse", "--verify", "--quiet", &ctx.branch]),
        NO_INPUT,
        NO_OUTPUT,
    );
    if result.is_err() {
        return Ok(0);
    }

    // goog/main must exist, a missing goog/main is a hint that the Android tree setup is not what
    // carbonite expects
    fork_and_exec(
        &ctx.console,
        &cwd,
        &argv(ctx, &["rev-parse", "--verify", "--quiet", "goog/main"]),
        NO_INPUT,
        NO_OUTPUT,
    )
    .map_err(|_| Error::BadArgument(format!("goog/main does not exist in {}", cwd.display())))?;

    // git format-patch
    let mut output = vec![];
    fork_and_exec(
        &ctx.console,
        &cwd,
        &argv(
            ctx,
            &[
                "format-patch",
                "--output-directory",
                output_dir.as_ref().to_str().ok_or(Error::BadArgument(
                    "failed to convert output_dir to &str".to_string(),
                ))?,
                &ctx.branch,
                "^goog/main",
            ],
        ),
        NO_INPUT,
        Some(&mut output),
    )?;
    Ok(output.into_iter().filter(|&b| b == b'\n').count())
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

fn switch_to_topic_branch<P: AsRef<Path>>(ctx: &Context, path: P) -> Result<(), Error> {
    let mut output = vec![];
    fork_and_exec(&ctx.console, &path, &argv(ctx, &["branch"]), NO_INPUT, Some(&mut output))?;
    let output = String::from_utf8(output).map_err(|_| Error::ChildNonUtf8)?;
    let lines: Vec<_> = output.lines().collect();

    if lines.contains(&format!("* {}", ctx.branch).as_ref()) {
        // already on the right branch, nothing to do
    } else if lines.contains(&format!("  {}", ctx.branch).as_ref()) {
        fork_and_exec(
            &ctx.console,
            &path,
            &argv(ctx, &["checkout", &ctx.branch]),
            NO_INPUT,
            NO_OUTPUT,
        )?;
    } else {
        fork_and_exec(
            &ctx.console,
            &path,
            &argv(ctx, &["checkout", "-b", &ctx.branch]),
            NO_INPUT,
            NO_OUTPUT,
        )?;
    }

    Ok(())
}

fn is_patch_already_applied<P: AsRef<Path>, R: Read + Copy>(
    ctx: &Context,
    cwd: P,
    patch: R,
) -> Result<bool, Error> {
    let mut output = vec![];
    fork_and_exec(
        &ctx.console,
        &cwd,
        &argv(ctx, &["apply", "--numstat"]),
        Some(patch),
        Some(&mut output),
    )?;
    let output = String::from_utf8(output).map_err(|_| Error::ChildNonUtf8)?;
    let mut paths: Vec<_> = output.lines().filter_map(|l| l.split('\t').nth(2)).collect();
    if paths.is_empty() {
        return Err(Error::ChildMissingExpectedOutput("apply --numstat: no paths".to_string()));
    }

    let mut output = vec![];
    fork_and_exec(
        &ctx.console,
        &cwd,
        &argv(ctx, &["patch-id", "--stable"]),
        Some(patch),
        Some(&mut output),
    )?;
    let output = String::from_utf8(output).map_err(|_| Error::ChildNonUtf8)?;
    let this_patch_id = output
        .split_whitespace()
        .next()
        .ok_or(Error::ChildMissingExpectedOutput("patch-id output".to_string()))?;

    let mut patches = vec![];
    let mut args = vec!["log", "--patch", "--no-merges", "--since", "6 months ago", "--"];
    args.append(&mut paths);
    fork_and_exec(&ctx.console, &cwd, &argv(ctx, &args), NO_INPUT, Some(&mut patches))?;

    let mut output = vec![];
    fork_and_exec(
        &ctx.console,
        &cwd,
        &argv(ctx, &["patch-id", "--stable"]),
        Some(&patches[..]),
        Some(&mut output),
    )?;
    let output = String::from_utf8(output).map_err(|_| Error::ChildNonUtf8)?;
    let existing_patch_ids: Vec<_> =
        output.lines().filter_map(|line| line.split_whitespace().next()).collect();

    Ok(existing_patch_ids.contains(&this_patch_id))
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

    #[test]
    fn test_git_apply_patch() {
        // setup git dir
        let root = tempfile::tempdir().unwrap();
        let ctx = dummy_context(root.path());
        fork_and_exec(&ctx.console, &root, &argv(&ctx, &["init"]), NO_INPUT, NO_OUTPUT).unwrap();
        fs::write(root.path().join("a.txt"), "hello\n").unwrap();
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

        // apply patches
        let patch_a = r#"
From bcbcd39382c390a4c4986da66ca891f0ab4bf883 Mon Sep 17 00:00:00 2001
From: Foo Bar <foo@bar.com>
Date: Wed, 8 Jul 2026 08:05:45 +0000
Subject: [PATCH 1/2] Modify a.txt

---
 a.txt | 2 +-
 1 file changed, 1 insertion(+), 1 deletion(-)

diff --git a/a.txt b/a.txt
index b6fc4c620b6..d84012fbd84 100644
--- a/a.txt
+++ b/a.txt
@@ -1 +1 @@
-hello
+modified
--
1.0
        "#;

        let patch_b = r#"
From 191fdbdd66ab9a0c2d8623e9986a79916d9e9748 Mon Sep 17 00:00:00 2001
From: Foo Bar <foo@bar.com>
Date: Wed, 8 Jul 2026 08:06:00 +0000
Subject: [PATCH 2/2] Add b.txt

---
 a.txt | 2 +-
 b.txt | 1 +
 2 files changed, 2 insertions(+), 1 deletion(-)
 create mode 100644 b.txt

diff --git a/a.txt b/a.txt
index 2e0996000b7..473ca42c206 100644
--- a/a.txt
+++ b/a.txt
@@ -1 +1 @@
-modified
+even more modified
diff --git a/b.txt b/b.txt
new file mode 100644
index 00000000000..3e757656cf3
--- /dev/null
+++ b/b.txt
@@ -0,0 +1 @@
+new
--
1.0
        "#;
        git_apply_patch(&ctx, root.path(), patch_a.as_bytes()).unwrap();
        git_apply_patch(&ctx, root.path(), patch_b.as_bytes()).unwrap();

        // attempting to apply a patch that already exists is a no-op
        git_apply_patch(&ctx, root.path(), patch_b.as_bytes()).unwrap();

        // verify results
        let mut output = vec![];
        fork_and_exec(&ctx.console, &root, &argv(&ctx, &["branch"]), NO_INPUT, Some(&mut output))
            .unwrap();
        let expected = b"* finalization\n";
        assert!(output.windows(expected.len()).any(|w| w == expected));

        let mut output = vec![];
        fork_and_exec(
            &ctx.console,
            &root,
            &argv(&ctx, &["log", "--format=%s"]),
            NO_INPUT,
            Some(&mut output),
        )
        .unwrap();
        let expected = b"Add b.txt\nModify a.txt\nInitial commit\n";
        assert!(output.windows(expected.len()).any(|w| w == expected));
    }

    #[test]
    fn test_git_worktree_to_git_dir() {
        // setup initial git dir
        let root = tempfile::tempdir().unwrap();
        let ctx = dummy_context(root.path());
        fork_and_exec(&ctx.console, &root, &argv(&ctx, &["init"]), NO_INPUT, NO_OUTPUT).unwrap();
        fork_and_exec(
            &ctx.console,
            &root,
            &argv(&ctx, &["commit", "--allow-empty", "-m", "Initial commit"]),
            NO_INPUT,
            NO_OUTPUT,
        )
        .unwrap();
        fs::write(root.path().join("a.txt"), "hello").unwrap();
        fork_and_exec(&ctx.console, &root, &argv(&ctx, &["add", "a.txt"]), NO_INPUT, NO_OUTPUT)
            .unwrap();
        fork_and_exec(
            &ctx.console,
            &root,
            &argv(&ctx, &["commit", "-m", "Add a.txt"]),
            NO_INPUT,
            NO_OUTPUT,
        )
        .unwrap();

        // setup worktree
        let worktree_root = tempfile::tempdir().unwrap();
        fork_and_exec(
            &ctx.console,
            &root,
            &argv(&ctx, &["worktree", "add", "-b", "foo", worktree_root.path().to_str().unwrap()]),
            NO_INPUT,
            NO_OUTPUT,
        )
        .unwrap();

        // verify worktree
        let ctx = dummy_context(worktree_root.path());
        let mut output = vec![];
        fork_and_exec(
            &ctx.console,
            &worktree_root,
            &argv(&ctx, &["log", "--format=%s"]),
            NO_INPUT,
            Some(&mut output),
        )
        .unwrap();
        let expected = b"Add a.txt\nInitial commit\n";
        assert!(output.windows(expected.len()).any(|w| w == expected));

        // convert worktree to git dir (and lose the original git history)
        git_worktree_to_git_dir(&ctx, ".").unwrap();
        let mut output = vec![];
        fork_and_exec(
            &ctx.console,
            &worktree_root,
            &argv(&ctx, &["log", "--format=%s"]),
            NO_INPUT,
            Some(&mut output),
        )
        .unwrap();
        let expected = b"base commit\n";
        assert!(output.windows(expected.len()).any(|w| w == expected));
    }
}
