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
use tempdir::{TemporaryFileSystem, TemporaryFileSystemBuilder};

pub mod tempdir;

pub use tempdir::ExpectedFileSystemDiffBuilder;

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

/// Content of dummy mainline-modules-info.json file
pub static MAINLINE_MODULES_INFO: &str = r#"
{
    "com.android.appsearch": {
        "module_sdk_project": "prebuilts/module_sdk/AppSearch",
        "module_proto_key": "APPSEARCH",
        "sdk_name": "appsearch-sdk"
    },
    "com.android.sdkext": {
        "module_sdk_project": "prebuilts/module_sdk/SdkExtensions",
        "module_proto_key": "SDK_EXTENSIONS",
        "sdk_name": "sdkextensions-sdk"
    }
}
"#;

/// Create a TemporaryFileSystem emulating a miniature Android tree.
///
/// The tree contains
///
///   - out/dist: artifacts from building mainline module SDKs (mainline_modules_sdks.sh)
///   - prebuilts/sdk/37.0: 37.0 is the latest finalized platform SDK
///   - prebuilts/sdk/extensions/23: 23 is the latest finalized SDK extension version
pub fn dummy_android_tree<P: AsRef<Path>>(root: P) -> TemporaryFileSystem {
    TemporaryFileSystemBuilder::new(&root)
        // mini android tree
        .file("build/release/OWNERS")
        .file("frameworks/base/core/api/current.txt")
        .file("frameworks/base/core/java/android/os/Build.java")
        .file("packages/modules/SdkExtensions/OWNERS")
        .file("prebuilts/sdk/37.0/finalized-flags.txt")
        .file_with_contents("prebuilts/sdk/extensions/README.md", b"- 22: Finalized together with Android 37.0 (all modules)\n")
        .file("prebuilts/sdk/extensions/23/public/art.jar")
        .file("vendor/google_shared/build/release/OWNERS")

        // artifacts from building the mainline-module-sdks (AppSearch, SdkExtensions)
        .file_with_contents(
            "out/dist/mainline-modules-info.json",
            MAINLINE_MODULES_INFO.as_bytes(),
        )
        .file("out/dist/mainline-sdks/for-latest-build/current/com.android.appsearch/gantry-metadata.json")
        .file("out/dist/mainline-sdks/for-latest-build/current/com.android.appsearch/sdk/appsearch-sdk-current-api-diff.txt")
        .zip_file("out/dist/mainline-sdks/for-latest-build/current/com.android.appsearch/sdk/appsearch-sdk-current.zip", &[
            ("Android.bp", b"data00"),
            ("hiddenapi/annotation-flags.csv", b"data01"),
            ("hiddenapi/filtered-flags.csv", b"data02"),
            ("hiddenapi/filtered-stub-flags.csv", b"data03"),
            ("hiddenapi/index.csv", b"data04"),
            ("hiddenapi/metadata.csv", b"data05"),
            ("hiddenapi/signature-patterns.csv", b"data06"),
            ("java_systemserver_libs/snapshot/jars/are/invalid/service-appsearch.jar", b"data07"),
            ("licenses/packages/modules/AppSearch/NOTICE", b"data08"),
            ("sdk_library/module-lib/framework-appsearch-removed.txt", b"data09"),
            ("sdk_library/module-lib/framework-appsearch-stubs.jar", b"data10"),
            ("sdk_library/module-lib/framework-appsearch.srcjar", b"data11"),
            ("sdk_library/module-lib/framework-appsearch.txt", b"data12"),
            ("sdk_library/module-lib/framework-appsearch_annotations.zip", b"data13"),
            ("sdk_library/public/framework-appsearch-removed.txt", b"data14"),
            ("sdk_library/public/framework-appsearch-stubs.jar", b"data15"),
            ("sdk_library/public/framework-appsearch.srcjar", b"data16"),
            ("sdk_library/public/framework-appsearch.txt", b"data17"),
            ("sdk_library/public/framework-appsearch_annotations.zip", b"data18"),
            ("sdk_library/system/framework-appsearch-removed.txt", b"data19"),
            ("sdk_library/system/framework-appsearch-stubs.jar", b"data20"),
            ("sdk_library/system/framework-appsearch.srcjar", b"data21"),
            ("sdk_library/system/framework-appsearch.txt", b"data22"),
            ("sdk_library/system/framework-appsearch_annotations.zip", b"data23"),
            ("snapshot-creation-build-number.txt", b"data24"),
            ])
                .file("out/dist/mainline-sdks/for-latest-build/current/com.android.sdkext/gantry-metadata.json")
                .file("out/dist/mainline-sdks/for-latest-build/current/com.android.sdkext/sdk/sdkextensions-sdk-current-api-diff.txt")
                .zip_file("out/dist/mainline-sdks/for-latest-build/current/com.android.sdkext/sdk/sdkextensions-sdk-current.zip", &[
                    ("Android.bp", b"data25"),
                    ("hiddenapi/annotation-flags.csv", b"data26"),
                    ("hiddenapi/filtered-flags.csv", b"data27"),
                    ("hiddenapi/filtered-stub-flags.csv", b"data28"),
                    ("hiddenapi/index.csv", b"data29"),
                    ("hiddenapi/metadata.csv", b"data30"),
                    ("hiddenapi/signature-patterns.csv", b"data31"),
                    ("licenses/build/soong/licenses/LICENSE", b"data32"),
                    ("licenses/build/soong/licenses/opensourcerequest", b"data33"),
                    ("sdk_library/module-lib/framework-sdkextensions-removed.txt", b"data34"),
                    ("sdk_library/module-lib/framework-sdkextensions-stubs.jar", b"data35"),
                    ("sdk_library/module-lib/framework-sdkextensions.srcjar", b"data36"),
                    ("sdk_library/module-lib/framework-sdkextensions.txt", b"data37"),
                    ("sdk_library/module-lib/framework-sdkextensions_annotations.zip", b"data38"),
                    ("sdk_library/public/framework-sdkextensions-removed.txt", b"data39"),
                    ("sdk_library/public/framework-sdkextensions-stubs.jar", b"data40"),
                    ("sdk_library/public/framework-sdkextensions.srcjar", b"data41"),
                    ("sdk_library/public/framework-sdkextensions.txt", b"data42"),
                    ("sdk_library/public/framework-sdkextensions_annotations.zip", b"data43"),
                    ("sdk_library/system/framework-sdkextensions-removed.txt", b"data44"),
                    ("sdk_library/system/framework-sdkextensions-stubs.jar", b"data45"),
                    ("sdk_library/system/framework-sdkextensions.srcjar", b"data46"),
                    ("sdk_library/system/framework-sdkextensions.txt", b"data47"),
                    ("sdk_library/system/framework-sdkextensions_annotations.zip", b"data48"),
                    ("snapshot-creation-build-number.txt", b"data49"),
                    ])
                        .git_repo("build/release")
                        .git_repo("frameworks/base")
                        .git_repo("packages/modules/SdkExtensions")
                        .git_repo("prebuilts/sdk")
                        .git_repo("vendor/google_shared/build/release")
                        .build()
}
