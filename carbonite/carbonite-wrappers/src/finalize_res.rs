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

//! Wrapper around the `finalize_res` script

use carbonite_common::{Context, Error};
use regex::Regex;

use crate::{NO_INPUT, fork_and_exec};

/// Wrapper around the `finalize_res` command.
///
/// Returns how many resources were finalized.
pub fn finalize_res(ctx: &Context) -> Result<usize, Error> {
    let staging_xml =
        ctx.android_top.join("frameworks/base/core/res/res/values/public-staging.xml");
    let staging_xml = staging_xml.to_str().ok_or(Error::BadArgument(
        "failed to convert path to public-staging.xml to &str".to_string(),
    ))?;
    let final_xml = ctx.android_top.join("frameworks/base/core/res/res/values/public-final.xml");
    let final_xml = final_xml.to_str().ok_or(Error::BadArgument(
        "failed to convert path to public-final.xml to &str".to_string(),
    ))?;

    let mut output = vec![];
    fork_and_exec(
        &ctx.console,
        &ctx.android_top,
        &["finalize_res", staging_xml, final_xml],
        NO_INPUT,
        Some(&mut output),
    )?;

    let output = String::from_utf8(output).map_err(|_| Error::ChildNonUtf8)?;
    let re = Regex::new(r"(?ms)^(\d+) resource\(s\) were finalized:$").unwrap();
    let caps = re.captures(&output).ok_or(Error::ChildMissingExpectedOutput(
        r"'\d+ resource(s) were finalized'".to_string(),
    ))?;
    let n: usize = caps[1].parse().expect(r"A \d+ string can be converted to usize");
    Ok(n)
}
