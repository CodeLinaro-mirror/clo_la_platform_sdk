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

//! Wrappers around `gen_sdk`

use carbonite_common::{Context, Error};

use crate::{NO_INPUT, NO_OUTPUT, fork_and_exec};

/// Generate a new SDK extension version.
///
/// The new SDK extension version will require all known mainline modules to be present and at the
/// new version.
pub fn gen_sdk(ctx: &Context) -> Result<(), Error> {
    let database_path =
        ctx.android_top.join("packages/modules/SdkExtensions/gen_sdk/extensions_db.textpb");
    let Some(database_path) = database_path.to_str() else {
        return Err(Error::BadArgument("failed to convert path to database to &str".to_string()));
    };
    fork_and_exec(
        &ctx.console,
        &ctx.android_top,
        &[
            "gen_sdk",
            "--database",
            database_path,
            "--action",
            "new_sdk",
            "--sdk",
            &ctx.sdk_ext_version.to_string(),
        ],
        NO_INPUT,
        NO_OUTPUT,
    )
}
