//! GitHub Releases update checker for desktop builds (Linux AppImage, macOS DMG, Windows MSI).

use std::cmp::Ordering;
use std::path::Path;
use std::time::Duration;

use serde::Deserialize;

/// Desktop target platform used to select the matching GitHub Release asset.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "other platform variants are constructed on their respective target OSes and in tests"
    )
)]
pub(crate) enum ReleasePlatform {
    /// Linux x86_64 `.AppImage`.
    LinuxX86_64,
    /// macOS Apple Silicon (`arm64`) `.dmg`.
    MacosArm64,
    /// macOS Intel (`x86_64`) `.dmg`.
    MacosX86_64,
    /// Windows x86_64 `.msi`.
    WindowsX86_64,
}

impl ReleasePlatform {
    /// Platform matching the currently running binary.
    #[must_use]
    pub(crate) const fn current() -> Self {
        #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
        {
            Self::MacosArm64
        }
        #[cfg(all(target_os = "macos", not(target_arch = "aarch64")))]
        {
            Self::MacosX86_64
        }
        #[cfg(target_os = "windows")]
        {
            Self::WindowsX86_64
        }
        #[cfg(not(any(target_os = "macos", target_os = "windows")))]
        {
            Self::LinuxX86_64
        }
    }
}

/// GitHub Releases list endpoint used by the checker.
pub(crate) const RELEASES_URL: &str =
    "https://api.github.com/repos/leonardobetti/PeltaComicReader/releases?per_page=20";

/// Overall HTTP deadline for one update check.
const CHECK_TIMEOUT: Duration = Duration::from_secs(10);

/// Result of a GitHub Releases lookup.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum UpdateStatus {
    /// No check has run yet.
    Idle,
    /// A check is in flight.
    Checking,
    /// The installed build is the newest AppImage release.
    UpToDate {
        /// Version string that was compared.
        checked_version: String,
    },
    /// A strictly newer AppImage release is available.
    Available {
        /// Newer release version, without a leading `v`.
        version: String,
        /// Trimmed release notes.
        notes: String,
        /// Direct `.AppImage` download URL.
        download_url: String,
        /// GitHub release page URL.
        release_url: String,
    },
    /// Network, rate-limit, or parse failure.
    Error(String),
}

/// One GitHub release payload.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub(crate) struct GitHubRelease {
    /// Tag such as `v0.2.0` or `0.2.0-alpha.1`.
    #[serde(default)]
    pub(crate) tag_name: String,
    /// Release page on GitHub.
    #[serde(default)]
    pub(crate) html_url: String,
    /// Markdown release notes.
    #[serde(default)]
    pub(crate) body: Option<String>,
    /// Draft releases are ignored.
    #[serde(default)]
    pub(crate) draft: bool,
    /// GitHub prerelease flag; still considered when an AppImage is attached.
    #[serde(default)]
    pub(crate) prerelease: bool,
    /// Uploaded files for this release.
    #[serde(default)]
    pub(crate) assets: Vec<GitHubAsset>,
}

/// One uploaded GitHub release asset.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub(crate) struct GitHubAsset {
    /// File name, used to detect `.AppImage` builds.
    #[serde(default)]
    pub(crate) name: String,
    /// Browser download URL for the asset.
    #[serde(default)]
    pub(crate) browser_download_url: String,
}

/// Parsed semantic version used for update comparisons.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Version {
    major: u64,
    minor: u64,
    patch: u64,
    pre: Vec<PreIdent>,
}

/// One prerelease identifier.
#[derive(Debug, Clone, PartialEq, Eq)]
enum PreIdent {
    /// Numeric identifier, compared as an integer.
    Num(u64),
    /// Alphanumeric identifier, compared as ASCII text.
    Text(String),
}

impl PartialOrd for Version {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Version {
    fn cmp(&self, other: &Self) -> Ordering {
        self.major
            .cmp(&other.major)
            .then(self.minor.cmp(&other.minor))
            .then(self.patch.cmp(&other.patch))
            .then_with(|| cmp_prerelease(&self.pre, &other.pre))
    }
}

/// Compare two version strings with the Pelta semver rules.
///
/// # Errors
///
/// Returns an error message when either side cannot be parsed.
#[cfg(test)]
fn compare_versions(left: &str, right: &str) -> Result<Ordering, String> {
    let left = parse_version_inner(left)?;
    let right = parse_version_inner(right)?;
    Ok(left.cmp(&right))
}

/// Parse `v0.2.0`, `0.2.0-alpha.1`, and similar tags.
///
/// # Errors
///
/// Returns an error message when `raw` is not a supported version.
#[cfg(test)]
fn parse_version(raw: &str) -> Result<(), String> {
    parse_version_inner(raw).map(|_| ())
}

fn parse_version_inner(raw: &str) -> Result<Version, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("empty version".to_owned());
    }
    let without_v = trimmed
        .strip_prefix('v')
        .or_else(|| trimmed.strip_prefix('V'))
        .unwrap_or(trimmed);
    let without_build = without_v.split('+').next().unwrap_or(without_v);
    let (core, pre_raw) = match without_build.split_once('-') {
        Some((core, pre)) => (core, Some(pre)),
        None => (without_build, None),
    };
    let mut parts = core.split('.');
    let major = parse_numeric_ident(parts.next(), "major")?;
    let minor = parse_numeric_ident(parts.next(), "minor")?;
    let patch = match parts.next() {
        Some(part) => parse_numeric_ident(Some(part), "patch")?,
        None => 0,
    };
    if parts.next().is_some() {
        return Err(format!("too many version components in {raw}"));
    }
    let pre = match pre_raw {
        Some("") => return Err(format!("empty prerelease in {raw}")),
        Some(pre) => parse_prerelease(pre)?,
        None => Vec::new(),
    };
    Ok(Version {
        major,
        minor,
        patch,
        pre,
    })
}

fn parse_numeric_ident(part: Option<&str>, label: &str) -> Result<u64, String> {
    let Some(part) = part else {
        return Err(format!("missing {label} version component"));
    };
    if part.is_empty() || !part.bytes().all(|b| b.is_ascii_digit()) {
        return Err(format!("invalid {label} version component {part}"));
    }
    part.parse::<u64>()
        .map_err(|_| format!("invalid {label} version component {part}"))
}

fn parse_prerelease(raw: &str) -> Result<Vec<PreIdent>, String> {
    let mut idents = Vec::new();
    for part in raw.split('.') {
        if part.is_empty() {
            return Err(format!("empty prerelease identifier in {raw}"));
        }
        if part.bytes().all(|b| b.is_ascii_digit()) {
            let value = part
                .parse::<u64>()
                .map_err(|_| format!("invalid prerelease identifier {part}"))?;
            idents.push(PreIdent::Num(value));
        } else if part.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') {
            idents.push(PreIdent::Text(part.to_owned()));
        } else {
            return Err(format!("invalid prerelease identifier {part}"));
        }
    }
    Ok(idents)
}

fn cmp_prerelease(left: &[PreIdent], right: &[PreIdent]) -> Ordering {
    match (left.is_empty(), right.is_empty()) {
        (true, true) => Ordering::Equal,
        (true, false) => Ordering::Greater,
        (false, true) => Ordering::Less,
        (false, false) => {
            for (a, b) in left.iter().zip(right.iter()) {
                let ordering = match (a, b) {
                    (PreIdent::Num(x), PreIdent::Num(y)) => x.cmp(y),
                    (PreIdent::Num(_), PreIdent::Text(_)) => Ordering::Less,
                    (PreIdent::Text(_), PreIdent::Num(_)) => Ordering::Greater,
                    (PreIdent::Text(x), PreIdent::Text(y)) => x.cmp(y),
                };
                if ordering != Ordering::Equal {
                    return ordering;
                }
            }
            left.len().cmp(&right.len())
        }
    }
}

/// Choose the newest release for the current platform that is strictly newer than `current_version`.
#[must_use]
pub(crate) fn select_best_update(
    current_version: &str,
    releases: &[GitHubRelease],
) -> UpdateStatus {
    select_best_update_for(current_version, releases, ReleasePlatform::current())
}

/// Choose the newest release matching `platform` that is strictly newer than `current_version`.
#[must_use]
pub(crate) fn select_best_update_for(
    current_version: &str,
    releases: &[GitHubRelease],
    platform: ReleasePlatform,
) -> UpdateStatus {
    let current = match parse_version_inner(current_version) {
        Ok(version) => version,
        Err(err) => return UpdateStatus::Error(format!("invalid current version: {err}")),
    };
    let mut best: Option<(Version, &GitHubRelease, &GitHubAsset)> = None;
    for release in releases {
        if release.draft {
            continue;
        }
        let Some(asset) = platform_release_asset(release, platform) else {
            continue;
        };
        let Ok(version) = parse_version_inner(&release.tag_name) else {
            continue;
        };
        let take = match &best {
            Some((best_version, _, _)) => version > *best_version,
            None => true,
        };
        if take {
            best = Some((version, release, asset));
        }
    }
    let Some((version, release, asset)) = best else {
        return UpdateStatus::UpToDate {
            checked_version: current_version.to_owned(),
        };
    };
    if version > current {
        let download_url = if asset.browser_download_url.trim().is_empty() {
            release.html_url.clone()
        } else {
            asset.browser_download_url.clone()
        };
        UpdateStatus::Available {
            version: display_version(&release.tag_name),
            notes: release.body.as_deref().unwrap_or("").trim().to_owned(),
            download_url,
            release_url: release.html_url.clone(),
        }
    } else {
        UpdateStatus::UpToDate {
            checked_version: current_version.to_owned(),
        }
    }
}

fn platform_release_asset(
    release: &GitHubRelease,
    platform: ReleasePlatform,
) -> Option<&GitHubAsset> {
    release.assets.iter().find(|asset| {
        let name = asset.name.to_ascii_lowercase();
        let has_ext = |expected: &str| {
            Path::new(&asset.name)
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case(expected))
        };
        match platform {
            ReleasePlatform::LinuxX86_64 => has_ext("appimage"),
            ReleasePlatform::WindowsX86_64 => has_ext("msi"),
            ReleasePlatform::MacosArm64 => {
                has_ext("dmg") && (name.contains("arm64") || name.contains("aarch64"))
            }
            ReleasePlatform::MacosX86_64 => {
                has_ext("dmg") && (name.contains("x86_64") || name.contains("intel"))
            }
        }
    })
}

fn display_version(tag: &str) -> String {
    tag.trim()
        .strip_prefix('v')
        .or_else(|| tag.trim().strip_prefix('V'))
        .unwrap_or(tag.trim())
        .to_owned()
}

/// Map an HTTP status from the Releases API into an update error when needed.
#[must_use]
pub(crate) fn status_from_http_code(status: u16) -> Option<UpdateStatus> {
    match status {
        200..=299 => None,
        403 | 429 => Some(UpdateStatus::Error(format!("GitHub rate limit ({status})"))),
        other => Some(UpdateStatus::Error(format!("GitHub Releases HTTP {other}"))),
    }
}

/// Parse a Releases API JSON body.
///
/// # Errors
///
/// Returns [`UpdateStatus::Error`] when the body is not a release array.
pub(crate) fn parse_releases_json(body: &str) -> Result<Vec<GitHubRelease>, UpdateStatus> {
    serde_json::from_str(body).map_err(|err| UpdateStatus::Error(format!("release JSON: {err}")))
}

/// Evaluate a completed HTTP response without touching the network.
#[must_use]
pub(crate) fn status_from_http_response(
    current_version: &str,
    status: u16,
    body: &str,
) -> UpdateStatus {
    if let Some(error) = status_from_http_code(status) {
        return error;
    }
    match parse_releases_json(body) {
        Ok(releases) => select_best_update(current_version, &releases),
        Err(error) => error,
    }
}

/// Map a ureq failure into [`UpdateStatus::Error`].
#[must_use]
pub(crate) fn status_from_ureq_error(err: &ureq::Error) -> UpdateStatus {
    match err {
        ureq::Error::StatusCode(code) => status_from_http_code(*code)
            .unwrap_or_else(|| UpdateStatus::Error(format!("GitHub Releases HTTP {code}"))),
        ureq::Error::Timeout(_) => UpdateStatus::Error("update check timed out".to_owned()),
        ureq::Error::HostNotFound => {
            UpdateStatus::Error("could not resolve api.github.com".to_owned())
        }
        other => UpdateStatus::Error(format!("update check failed: {other}")),
    }
}

/// Fetch GitHub Releases and return the update status for `current_version`.
///
/// This blocks the calling thread and must run on a background executor.
#[must_use]
pub(crate) fn check_github_releases(current_version: &str) -> UpdateStatus {
    let user_agent = format!("PeltaComicReader/{current_version}");
    let config = ureq::Agent::config_builder()
        .timeout_global(Some(CHECK_TIMEOUT))
        .user_agent(user_agent)
        .build();
    let agent: ureq::Agent = config.into();
    let mut response = match agent
        .get(RELEASES_URL)
        .header("Accept", "application/vnd.github+json")
        .call()
    {
        Ok(response) => response,
        Err(err) => return status_from_ureq_error(&err),
    };
    let status = response.status().as_u16();
    let body = match response.body_mut().read_to_string() {
        Ok(body) => body,
        Err(err) => return status_from_ureq_error(&err),
    };
    status_from_http_response(current_version, status, &body)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn asset(name: &str, url: &str) -> GitHubAsset {
        GitHubAsset {
            name: name.to_owned(),
            browser_download_url: url.to_owned(),
        }
    }

    fn release(tag: &str, assets: Vec<GitHubAsset>, body: &str) -> GitHubRelease {
        GitHubRelease {
            tag_name: tag.to_owned(),
            html_url: format!(
                "https://github.com/leonardobetti/PeltaComicReader/releases/tag/{tag}"
            ),
            body: Some(body.to_owned()),
            draft: false,
            prerelease: tag.contains('-'),
            assets,
        }
    }

    #[test]
    fn parse_plain_and_prerelease_tags() {
        parse_version("v0.2.0").expect("plain");
        parse_version("0.2.0-alpha.1").expect("prerelease");
        parse_version("v0.2.0-alpha.1+build.7").expect("build metadata");
        assert!(parse_version("").is_err(), "empty versions must fail");
        assert!(parse_version("not-a-version").is_err(), "garbage must fail");
    }

    #[test]
    fn semver_orders_releases_and_prereleases() {
        assert_eq!(
            compare_versions("0.2.0", "0.2.0-alpha.1").expect("cmp"),
            Ordering::Greater
        );
        assert_eq!(
            compare_versions("0.2.0-alpha.2", "0.2.0-alpha.1").expect("cmp"),
            Ordering::Greater
        );
        assert_eq!(
            compare_versions("v0.2.0-alpha.1", "0.2.0-alpha.1").expect("cmp"),
            Ordering::Equal
        );
        assert_eq!(
            compare_versions("0.2.1-alpha.1", "0.2.0").expect("cmp"),
            Ordering::Greater
        );
        assert_eq!(
            compare_versions("0.2.0-alpha.1", "0.2.0-beta.1").expect("cmp"),
            Ordering::Less
        );
        assert_eq!(
            compare_versions("0.10.0", "0.9.9").expect("cmp"),
            Ordering::Greater
        );
    }

    #[test]
    fn appimage_filter_ignores_tauri_only_releases() {
        let releases = vec![
            release(
                "v0.1.9",
                vec![
                    asset(
                        "PeltaComicReader_0.1.9_amd64.deb",
                        "https://example.test/deb",
                    ),
                    asset("PeltaComicReader_0.1.9_x64.dmg", "https://example.test/dmg"),
                    asset(
                        "PeltaComicReader_0.1.9_x64-setup.exe",
                        "https://example.test/exe",
                    ),
                ],
                "legacy tauri",
            ),
            release(
                "v0.2.0-alpha.2",
                vec![asset(
                    "PeltaComicReader-0.2.0-alpha.2-x86_64.AppImage",
                    "https://example.test/pelta.AppImage",
                )],
                "  notes for alpha 2  ",
            ),
        ];
        match select_best_update_for("0.2.0-alpha.1", &releases, ReleasePlatform::LinuxX86_64) {
            UpdateStatus::Available {
                version,
                notes,
                download_url,
                release_url,
            } => {
                assert_eq!(version, "0.2.0-alpha.2");
                assert_eq!(notes, "notes for alpha 2");
                assert_eq!(download_url, "https://example.test/pelta.AppImage");
                assert!(
                    release_url.contains("v0.2.0-alpha.2"),
                    "release page should name the tag"
                );
            }
            other => panic!("expected Available, got {other:?}"),
        }
    }

    #[test]
    fn selects_platform_specific_assets_for_windows_and_macos() {
        let releases = vec![release(
            "v0.2.0",
            vec![
                asset(
                    "PeltaComicReader-linux-x86_64.AppImage",
                    "https://example.test/linux.AppImage",
                ),
                asset(
                    "PeltaComicReader-macos-arm64.dmg",
                    "https://example.test/macos-arm64.dmg",
                ),
                asset(
                    "PeltaComicReader-macos-x86_64.dmg",
                    "https://example.test/macos-x86_64.dmg",
                ),
                asset(
                    "PeltaComicReader-windows-x86_64.msi",
                    "https://example.test/windows-x86_64.msi",
                ),
            ],
            "multi-platform release",
        )];

        for (platform, expected_url) in [
            (
                ReleasePlatform::LinuxX86_64,
                "https://example.test/linux.AppImage",
            ),
            (
                ReleasePlatform::MacosArm64,
                "https://example.test/macos-arm64.dmg",
            ),
            (
                ReleasePlatform::MacosX86_64,
                "https://example.test/macos-x86_64.dmg",
            ),
            (
                ReleasePlatform::WindowsX86_64,
                "https://example.test/windows-x86_64.msi",
            ),
        ] {
            match select_best_update_for("0.2.0-alpha.1", &releases, platform) {
                UpdateStatus::Available {
                    version,
                    download_url,
                    ..
                } => {
                    assert_eq!(version, "0.2.0");
                    assert_eq!(download_url, expected_url);
                }
                other => panic!("expected Available for {platform:?}, got {other:?}"),
            }
        }
    }

    #[test]
    fn current_or_older_appimage_is_up_to_date() {
        let releases = vec![release(
            "v0.2.0-alpha.1",
            vec![asset(
                "Pelta.AppImage",
                "https://example.test/pelta.AppImage",
            )],
            "same",
        )];
        assert_eq!(
            select_best_update("0.2.0-alpha.1", &releases),
            UpdateStatus::UpToDate {
                checked_version: "0.2.0-alpha.1".to_owned()
            }
        );
        assert_eq!(
            select_best_update("0.2.0", &releases),
            UpdateStatus::UpToDate {
                checked_version: "0.2.0".to_owned()
            }
        );
    }

    #[test]
    fn missing_appimage_assets_never_offer_an_update() {
        let releases = vec![release(
            "v9.9.9",
            vec![asset("notes.txt", "https://example.test/notes.txt")],
            "no binary",
        )];
        assert_eq!(
            select_best_update("0.2.0-alpha.1", &releases),
            UpdateStatus::UpToDate {
                checked_version: "0.2.0-alpha.1".to_owned()
            }
        );
    }

    #[test]
    fn http_403_and_429_map_to_rate_limit_errors() {
        assert_eq!(
            status_from_http_code(403),
            Some(UpdateStatus::Error("GitHub rate limit (403)".to_owned()))
        );
        assert_eq!(
            status_from_http_code(429),
            Some(UpdateStatus::Error("GitHub rate limit (429)".to_owned()))
        );
        assert_eq!(status_from_http_code(200), None);
        assert_eq!(
            status_from_http_response("0.2.0-alpha.1", 403, "[]"),
            UpdateStatus::Error("GitHub rate limit (403)".to_owned())
        );
    }

    #[test]
    fn parse_errors_and_network_errors_map_cleanly() {
        match parse_releases_json("{not json") {
            Err(UpdateStatus::Error(message)) => {
                assert!(
                    message.starts_with("release JSON:"),
                    "parse errors should be labelled, got {message}"
                );
            }
            other => panic!("expected parse error, got {other:?}"),
        }
        let timeout = status_from_ureq_error(&ureq::Error::Timeout(ureq::Timeout::Global));
        assert_eq!(
            timeout,
            UpdateStatus::Error("update check timed out".to_owned())
        );
        let host = status_from_ureq_error(&ureq::Error::HostNotFound);
        assert_eq!(
            host,
            UpdateStatus::Error("could not resolve api.github.com".to_owned())
        );
        let status = status_from_ureq_error(&ureq::Error::StatusCode(429));
        assert_eq!(
            status,
            UpdateStatus::Error("GitHub rate limit (429)".to_owned())
        );
    }

    #[test]
    fn successful_json_selects_newer_appimage() {
        let body = r#"[
            {
                "tag_name": "v0.1.9",
                "html_url": "https://github.com/leonardobetti/PeltaComicReader/releases/tag/v0.1.9",
                "body": "tauri",
                "draft": false,
                "prerelease": false,
                "assets": [
                    {"name": "Pelta.dmg", "browser_download_url": "https://example.test/dmg"}
                ]
            },
            {
                "tag_name": "v0.2.0",
                "html_url": "https://github.com/leonardobetti/PeltaComicReader/releases/tag/v0.2.0",
                "body": "gpui",
                "draft": false,
                "prerelease": false,
                "assets": [
                    {"name": "PeltaComicReader-0.2.0-x86_64.AppImage", "browser_download_url": "https://example.test/appimage"},
                    {"name": "PeltaComicReader-macos-arm64.dmg", "browser_download_url": "https://example.test/macos-arm64.dmg"},
                    {"name": "PeltaComicReader-macos-x86_64.dmg", "browser_download_url": "https://example.test/macos-x86_64.dmg"},
                    {"name": "PeltaComicReader-windows-x86_64.msi", "browser_download_url": "https://example.test/windows-x86_64.msi"}
                ]
            }
        ]"#;
        match status_from_http_response("0.2.0-alpha.1", 200, body) {
            UpdateStatus::Available {
                version,
                download_url,
                ..
            } => {
                assert_eq!(version, "0.2.0");
                let expected = match ReleasePlatform::current() {
                    ReleasePlatform::LinuxX86_64 => "https://example.test/appimage",
                    ReleasePlatform::MacosArm64 => "https://example.test/macos-arm64.dmg",
                    ReleasePlatform::MacosX86_64 => "https://example.test/macos-x86_64.dmg",
                    ReleasePlatform::WindowsX86_64 => "https://example.test/windows-x86_64.msi",
                };
                assert_eq!(download_url, expected);
            }
            other => panic!("expected Available, got {other:?}"),
        }
    }
}
