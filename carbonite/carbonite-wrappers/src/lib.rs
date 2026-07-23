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

//! Abstractions around external commands called by carbonite

use std::{
    io::{BufRead, BufReader, Read, Write},
    path::Path,
    process::{Command, Stdio},
    thread,
};

use carbonite_common::{Console, Error};

mod build_flag;
mod build_server;
mod finalize_res;
mod gen_sdk;
mod git;
mod soong;
mod unpack_module_sdks;
mod unpack_platform_sdk;

pub use build_flag::{get_build_flag, set_build_flags, set_build_flags_temporarily};
pub use build_server::{fetch_artifact, latest_successful_build};
pub use finalize_res::finalize_res;
pub use gen_sdk::gen_sdk;
pub use git::{
    git_apply_patches, git_commit, git_format_patches, git_reset_and_clean,
    git_worktree_to_git_dir, strip_common_indentation,
};
pub use soong::soong;
pub use unpack_module_sdks::unpack_module_sdks;
pub use unpack_platform_sdk::unpack_platform_sdk;

const NO_INPUT: Option<&[u8]> = None;

const NO_OUTPUT: Option<Vec<u8>> = None;

fn fork_and_exec<P: AsRef<Path>, R: Read, W: Write + Send>(
    console: &Console,
    cwd: P,
    argv: &[&str],
    input: Option<R>,
    output: Option<W>,
) -> Result<(), Error> {
    if argv.is_empty() {
        return Err(Error::BadArgument("empty argv".to_string()));
    }

    let stdin = if input.is_some() { Stdio::piped() } else { Stdio::null() };

    let mut child = Command::new(argv[0])
        .args(&argv[1..])
        .current_dir(&cwd)
        .stdin(stdin)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| {
            Error::ChildExec(e, cwd.as_ref().to_string_lossy().to_string(), argv.join(" "))
        })?;

    if let Some(mut reader) = input {
        let mut stdin = child.stdin.take().expect("unable to take stdin");
        std::io::copy(&mut reader, &mut stdin).map_err(Error::Io)?;
    }

    let stdout = child.stdout.take().expect("unable to take stdout");
    let stderr = child.stderr.take().expect("unable to take stderr");

    thread::scope(|scope| {
        scope.spawn(|| {
            let mut output = output;
            let reader = BufReader::new(stdout);
            for line in reader.lines() {
                match line {
                    Ok(text) => {
                        console.println(&text);
                        if let Some(ref mut output) = output {
                            let _ = output.write_all(text.as_bytes());
                            let _ = output.write_all(b"\n");
                        }
                    }
                    Err(e) => console.println(&format!("{}", e)),
                }
            }
        });
        scope.spawn(|| {
            let reader = BufReader::new(stderr);
            for line in reader.lines() {
                match line {
                    Ok(text) => console.println(&text),
                    Err(e) => console.println(&format!("{}", e)),
                }
            }
        });
    });

    let retval = child.wait().map_err(Error::Io)?;
    if !retval.success() {
        return Err(Error::ChildNonZero(argv.join(" ")));
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fork_and_exec() {
        let console = Console {};
        fork_and_exec(&console, "/", &["true"], NO_INPUT, NO_OUTPUT).unwrap();
        fork_and_exec(&console, ".", &["whoami", "--version"], NO_INPUT, NO_OUTPUT).unwrap();
        assert!(fork_and_exec(&console, "/", &["false"], NO_INPUT, NO_OUTPUT).is_err()); // returns non-zero
        assert!(
            fork_and_exec(&console, "/", &["command-does-not-exist"], NO_INPUT, NO_OUTPUT).is_err()
        );
    }

    #[test]
    fn test_fork_and_exec_with_output() {
        let console = Console {};
        let mut output = vec![];
        fork_and_exec(
            &console,
            "/",
            &["date", "--date", "2026-01-01 00:00", "--utc", "+%s"],
            NO_INPUT,
            Some(&mut output),
        )
        .unwrap();
        assert_eq!(output, b"1767225600\n");
    }

    #[test]
    fn test_fork_and_exec_with_input() {
        let console = Console {};
        let mut output = vec![];
        let input: &[u8] = b"foobar";
        fork_and_exec(
            &console,
            "/",
            &["tr", "[:lower:]", "[:upper:]"],
            Some(input),
            Some(&mut output),
        )
        .unwrap();
        assert_eq!(output, b"FOOBAR\n");
    }
}
