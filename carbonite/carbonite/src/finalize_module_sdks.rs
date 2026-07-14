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

//! The finalize-mainline-sdks node of the finalization graph

use anyhow::{Context as _, Result};
use carbonite_common::Context;
use carbonite_wrappers::{git_commit, git_commit_format, soong, unpack_module_sdks};
use std::path::Path;

pub fn run<P: AsRef<Path>>(ctx: &Context, mainline_sdks_top: P) -> Result<()> {
    let commit_msg = git_commit_format!(
        r#"
    Finalize SDK extension {}

    Finalized as part of Android {}.
    Artifacts imported from {}.

    Bug: {}
    Test: N/A
    "#,
        ctx.sdk_ext_version,
        ctx.api_level,
        &ctx.build_url(),
        ctx.bug,
    );

    soong(ctx, &["unpack-module-sdks"])?;
    unpack_module_sdks(ctx, mainline_sdks_top).context("failed to unpack module sdks")?;
    git_commit(ctx, "prebuilts/sdk", &commit_msg)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use carbonite_testing::{ExpectedFileSystemDiffBuilder, dummy_android_tree, dummy_context};

    #[test]
    #[ignore = "PATH not set on build server, skip until the unpack-module-sdks source has been merged into carbonite"]
    fn test_run() {
        let root = tempfile::tempdir().unwrap();
        let root = root.path();
        let fs = dummy_android_tree(root);
        let ctx = dummy_context(root);

        run(&ctx, root.join("out").join("dist")).unwrap();

        let expected = ExpectedFileSystemDiffBuilder::new()
            .added_with_contents("prebuilts/sdk/extensions/23/module-lib/api/framework-appsearch-removed.txt", b"data09")
            .added_with_contents("prebuilts/sdk/extensions/23/module-lib/api/framework-appsearch.txt", b"data12")
            .added_with_contents("prebuilts/sdk/extensions/23/module-lib/api/framework-sdkextensions-removed.txt", b"data34")
            .added_with_contents("prebuilts/sdk/extensions/23/module-lib/api/framework-sdkextensions.txt", b"data37")
            .added_with_contents("prebuilts/sdk/extensions/23/module-lib/framework-appsearch.jar", b"data10")
            .added_with_contents("prebuilts/sdk/extensions/23/module-lib/framework-sdkextensions.jar", b"data35")
            .added_with_contents("prebuilts/sdk/extensions/23/public/api/framework-appsearch-removed.txt", b"data14")
            .added_with_contents("prebuilts/sdk/extensions/23/public/api/framework-appsearch.txt", b"data17")
            .added_with_contents("prebuilts/sdk/extensions/23/public/api/framework-sdkextensions-removed.txt", b"data39")
            .added_with_contents("prebuilts/sdk/extensions/23/public/api/framework-sdkextensions.txt", b"data42")
            .added_with_contents("prebuilts/sdk/extensions/23/public/framework-appsearch.jar", b"data15")
            .added_with_contents("prebuilts/sdk/extensions/23/public/framework-sdkextensions.jar", b"data40")
            .added_with_contents("prebuilts/sdk/extensions/23/system/api/framework-appsearch-removed.txt", b"data19")
            .added_with_contents("prebuilts/sdk/extensions/23/system/api/framework-appsearch.txt", b"data22")
            .added_with_contents("prebuilts/sdk/extensions/23/system/api/framework-sdkextensions-removed.txt", b"data44")
            .added_with_contents("prebuilts/sdk/extensions/23/system/api/framework-sdkextensions.txt", b"data47")
            .added_with_contents("prebuilts/sdk/extensions/23/system/framework-appsearch.jar", b"data20")
            .added_with_contents("prebuilts/sdk/extensions/23/system/framework-sdkextensions.jar", b"data45")
            .changed("prebuilts/sdk/extensions/README.md", b"- 22: Finalized together with Android 37.0 (all modules)\n- 23: Finalized together with Android 37.1 (all modules)\n")
            .build();

        fs.check_expected(&expected).unwrap();
    }
}
