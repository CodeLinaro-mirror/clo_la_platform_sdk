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

//! Data structures representing various version numbers

use std::{fmt::Display, str::FromStr};

/// An Android platform API level, e.g. "37.1"
#[derive(Clone, Debug, PartialEq)]
pub struct ApiLevel {
    /// The major component of the version, e.g. "37" for "37.1"
    pub major: u32,

    /// The minor component of the version, e.g. "1" for "37.1"
    pub minor: u32,
}

impl FromStr for ApiLevel {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let parts: Vec<&str> = s.split('.').collect();
        let errmsg = format!(
            "invalid API level format '{}': must be 'MAJOR' or 'MAJOR.MINOR', where MAJOR is a non-zero unsigned integer and MINOR is an unsigned integer",
            s
        );
        if s.is_empty() {
            return Err(errmsg);
        }
        let (major, minor) = match parts.len() {
            1 => (parts[0].parse::<u32>().map_err(|_| errmsg.clone())?, 0),
            2 => (
                parts[0].parse::<u32>().map_err(|_| errmsg.clone())?,
                parts[1].parse::<u32>().map_err(|_| errmsg.clone())?,
            ),
            _ => return Err(errmsg),
        };
        if major == 0 {
            return Err(errmsg);
        }
        Ok(ApiLevel { major, minor })
    }
}

impl Display for ApiLevel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}.{}", self.major, self.minor)
    }
}

impl ApiLevel {
    /// True if this ApiLevel represents a major release (as opposed to a minor release)
    pub fn is_major(&self) -> bool {
        self.minor == 0
    }
}

/// An SDK extension version, e.g. "23"
#[derive(Clone, Debug, PartialEq)]
pub struct SdkExtensionVersion(pub u32);

impl FromStr for SdkExtensionVersion {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let errmsg =
            format!("invalid SDK extension version '{}': must be a non-zero unsigned integer", s);
        let value = s.parse::<u32>().map_err(|_| errmsg.clone())?;
        if value == 0 {
            return Err(errmsg);
        }
        Ok(SdkExtensionVersion(value))
    }
}

impl Display for SdkExtensionVersion {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_apilevel_from_str() {
        assert_eq!(ApiLevel::from_str("1"), Ok(ApiLevel { major: 1, minor: 0 }));
        assert_eq!("1.2".parse(), Ok(ApiLevel { major: 1, minor: 2 }));

        assert_eq!(
            ApiLevel::from_str(""),
            Err("invalid API level format '': must be 'MAJOR' or 'MAJOR.MINOR', where MAJOR is a non-zero unsigned integer and MINOR is an unsigned integer".to_string())
        );
        assert_eq!(
            ApiLevel::from_str("0"),
            Err("invalid API level format '0': must be 'MAJOR' or 'MAJOR.MINOR', where MAJOR is a non-zero unsigned integer and MINOR is an unsigned integer".to_string())
        );
        assert_eq!(
            ApiLevel::from_str("0.0"),
            Err("invalid API level format '0.0': must be 'MAJOR' or 'MAJOR.MINOR', where MAJOR is a non-zero unsigned integer and MINOR is an unsigned integer".to_string())
        );
        assert_eq!(
            ApiLevel::from_str("-1"),
            Err("invalid API level format '-1': must be 'MAJOR' or 'MAJOR.MINOR', where MAJOR is a non-zero unsigned integer and MINOR is an unsigned integer".to_string())
        );
        assert_eq!(
            ApiLevel::from_str("-1.0"),
            Err("invalid API level format '-1.0': must be 'MAJOR' or 'MAJOR.MINOR', where MAJOR is a non-zero unsigned integer and MINOR is an unsigned integer".to_string())
        );
        assert_eq!(
            ApiLevel::from_str("1.-2"),
            Err("invalid API level format '1.-2': must be 'MAJOR' or 'MAJOR.MINOR', where MAJOR is a non-zero unsigned integer and MINOR is an unsigned integer".to_string())
        );
        assert_eq!(
            ApiLevel::from_str("0"),
            Err("invalid API level format '0': must be 'MAJOR' or 'MAJOR.MINOR', where MAJOR is a non-zero unsigned integer and MINOR is an unsigned integer".to_string())
        );
        assert_eq!(
            ApiLevel::from_str("foo"),
            Err("invalid API level format 'foo': must be 'MAJOR' or 'MAJOR.MINOR', where MAJOR is a non-zero unsigned integer and MINOR is an unsigned integer".to_string())
        );
        assert_eq!(
            ApiLevel::from_str("1.foo"),
            Err("invalid API level format '1.foo': must be 'MAJOR' or 'MAJOR.MINOR', where MAJOR is a non-zero unsigned integer and MINOR is an unsigned integer".to_string())
        );
        assert_eq!(
            ApiLevel::from_str("1.2.3"),
            Err("invalid API level format '1.2.3': must be 'MAJOR' or 'MAJOR.MINOR', where MAJOR is a non-zero unsigned integer and MINOR is an unsigned integer".to_string())
        );
    }

    #[test]
    fn test_apilevel_is_major() {
        assert!(ApiLevel::from_str("1").unwrap().is_major());
        assert!(ApiLevel::from_str("1.0").unwrap().is_major());
        assert!(!ApiLevel::from_str("1.1").unwrap().is_major());
    }

    #[test]
    fn test_sdkextversion_from_str() {
        assert_eq!(SdkExtensionVersion::from_str("1"), Ok(SdkExtensionVersion(1)));
        assert_eq!("42".parse(), Ok(SdkExtensionVersion(42)));

        assert_eq!(
            SdkExtensionVersion::from_str(""),
            Err("invalid SDK extension version '': must be a non-zero unsigned integer".to_string())
        );
        assert_eq!(
            SdkExtensionVersion::from_str("0"),
            Err("invalid SDK extension version '0': must be a non-zero unsigned integer"
                .to_string())
        );
        assert_eq!(
            SdkExtensionVersion::from_str("-1"),
            Err("invalid SDK extension version '-1': must be a non-zero unsigned integer"
                .to_string())
        );
        assert_eq!(
            SdkExtensionVersion::from_str("1.0"),
            Err("invalid SDK extension version '1.0': must be a non-zero unsigned integer"
                .to_string())
        );
        assert_eq!(
            SdkExtensionVersion::from_str("foo"),
            Err("invalid SDK extension version 'foo': must be a non-zero unsigned integer"
                .to_string())
        );
    }
}
