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

//! Patch files applied by carbonite during finalization

use std::collections::HashSet;

/// When a PatchFile should be applied: always or only when finalizing a major SDK.
#[derive(PartialEq)]
pub enum WhenToApply {
    /// Apply this patch whether finalizing a major or minor SDKs
    Always,

    /// Apply this patch only if finalizing a major SDK
    OnlyMajor,
}

/// A git format-patch created patch file
pub struct PatchFile {
    /// The complete contents of the patch: header with author and commit message and body with file
    /// diffs
    pub contents: &'static [u8],

    /// The git project relative to the root of the Android tree, e.g. "frameworks/base"
    pub project: &'static str,

    /// When to apply this patch: when finalizing either a minor or major SDK, or only a major SDK
    pub when: WhenToApply,
}

/// Patches shipped with carbonite, to be applied during finalization. The order is important:
/// patches will be applied in the order listed here.
pub const BUNDLED_PATCHES: [PatchFile; 1] = [PatchFile {
    contents: validate_patch(include_bytes!(
        "../patches/frameworks/base/0001-Add-Build.VERSION_CODES_FULL.CINNAMON_BUN_2.patch"
    )),
    project: "frameworks/base",
    when: WhenToApply::Always,
}];

/// The set of projects that carbonite potentially modifies. Needed when preparing the build server
/// or when running git format-patch.
///
/// The implementation is a mix of a hard-coded list and the projects listed in BUNDLED_PATCHES. A
/// more robust approach would be to leverage `repo` or by parsing .repo/manifests, but those are
/// not guaranteed to exist on the build server.
pub fn potentially_modified_projects() -> HashSet<&'static str> {
    let mut projects = HashSet::from([
        "build/release",
        "frameworks/base",
        "packages/modules/SdkExtensions",
        "prebuilts/sdk",
        "vendor/google_shared/build/release",
    ]);
    projects.extend(BUNDLED_PATCHES.iter().map(|x| x.project));
    projects
}

const fn validate_patch(bytes: &'static [u8]) -> &'static [u8] {
    assert!(!contains_bytes(bytes, b"Change-Id:"), "Patch contains forbidden pattern 'Change-Id:'");
    bytes
}

const fn contains_bytes(haystack: &[u8], needle: &[u8]) -> bool {
    if needle.is_empty() {
        return true;
    }
    if haystack.len() < needle.len() {
        return false;
    }

    let mut i = 0;
    while i <= haystack.len() - needle.len() {
        let mut j = 0;
        let mut matches = true;
        while j < needle.len() {
            if haystack[i + j] != needle[j] {
                matches = false;
                break;
            }
            j += 1;
        }
        if matches {
            return true;
        }
        i += 1;
    }

    false
}
