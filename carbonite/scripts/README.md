A collection of scripts that are convenient when developing `carbonite`.

# Scripts

  * `preupload.sh`: pre-upload checks (rustfmt, clippy, no duplicate file
    comments or FIXMEs, commit message checks)
  * `preupload-all-commits.sh`: verify that all CLs not merged upstream pass
    tests and `preupload.sh`
  * `clippy.sh`: run cargo clippy on Rust code
  * `rustfmt.sh`: format all Rust code

# Compatibility

Some of the scripts depend on non-standard tools like `cargo`, `fdfind` and `rg`.
