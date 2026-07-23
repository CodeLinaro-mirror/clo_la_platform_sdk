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

//! Collect carbonite generated modifications to the Android tree as patch files

use anyhow::{Result, ensure};
use carbonite_common::Context;
use carbonite_patches::potentially_modified_projects;
use carbonite_wrappers::git_format_patches;
use std::{fs, path::Path};

pub fn run<P: AsRef<Path>>(ctx: &Context, patch_dir: P) -> Result<()> {
    ensure!(
        !fs::exists(patch_dir.as_ref())?,
        "patch dir '{}' exists (and this command would overwrite it)",
        patch_dir.as_ref().display()
    );
    for project in potentially_modified_projects().into_iter() {
        let output_dir = patch_dir.as_ref().join(project);
        let n = git_format_patches(ctx, project, output_dir)?;
        ctx.console.println(&format!("{project}: {n} patch file(s)"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use carbonite_testing::{dummy_android_tree, dummy_context};
    use carbonite_wrappers::git_commit;

    #[test]
    fn test_run() {
        let root = tempfile::tempdir().unwrap();
        let root = root.path();
        let _ = dummy_android_tree(root);
        let ctx = dummy_context(root);

        fs::write(root.join("frameworks/base/a.txt"), "a").unwrap();
        git_commit(&ctx, "frameworks/base", "Add a.txt").unwrap();

        fs::write(root.join("frameworks/base/b.txt"), "b").unwrap();
        git_commit(&ctx, "frameworks/base", "Add b.txt").unwrap();

        run(&ctx, root.join("patches")).unwrap();

        let path = root.join("patches/frameworks/base/0001-Add-a.txt.patch");
        assert!(fs::exists(&path).unwrap());
        let patch = fs::read_to_string(&path).unwrap();
        assert!(patch.contains("Subject: [PATCH 1/2] Add a.txt\n"));

        let path = root.join("patches/frameworks/base/0002-Add-b.txt.patch");
        assert!(fs::exists(&path).unwrap());
        let patch = fs::read_to_string(&path).unwrap();
        assert!(patch.contains("Subject: [PATCH 2/2] Add b.txt\n"));
    }
}
