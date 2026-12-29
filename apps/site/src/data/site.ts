export const REPO_SLUG = "leonardobetti/PeltaComicReader";
export const REPO_URL = `https://github.com/${REPO_SLUG}`;
export const KOFI_URL = "https://ko-fi.com/leonardobetti";
export const RELEASES_PAGE = `${REPO_URL}/releases`;
export const RELEASES_API_URL = `https://api.github.com/repos/${REPO_SLUG}/releases?per_page=20`;

export type DownloadKey =
  "linux" | "macArm" | "macIntel" | "windows" | "android";

export type DownloadLinks = Record<DownloadKey, string>;

export interface ResolvedReleaseDownloads {
  downloads: DownloadLinks;
  releasePage: string;
}

interface GitHubReleaseAsset {
  browser_download_url?: string;
  name?: string;
}

interface GitHubRelease {
  assets?: GitHubReleaseAsset[];
  draft?: boolean;
  html_url?: string;
  prerelease?: boolean;
}

const ASSET_PATTERNS: Record<DownloadKey, RegExp> = {
  linux: /\.AppImage$/iu,
  macArm: /(?:arm64|aarch64).*\.dmg$/iu,
  macIntel: /(?:x86_64|x64).*\.dmg$/iu,
  windows: /\.msi$/iu,
  android: /\.apk$/iu,
};

export const DEFAULT_DOWNLOADS: DownloadLinks = {
  linux: RELEASES_PAGE,
  macArm: RELEASES_PAGE,
  macIntel: RELEASES_PAGE,
  windows: RELEASES_PAGE,
  android: RELEASES_PAGE,
};

export function resolveDownloadsFromReleases(
  releases: GitHubRelease[]
): ResolvedReleaseDownloads {
  const published = releases.filter((release) => !release.draft);
  const ordered = [
    ...published.filter((release) => !release.prerelease),
    ...published.filter((release) => release.prerelease),
  ];

  const downloads: DownloadLinks = { ...DEFAULT_DOWNLOADS };
  const keys = Object.keys(ASSET_PATTERNS) as DownloadKey[];

  for (const key of keys) {
    const pattern = ASSET_PATTERNS[key];
    for (const release of ordered) {
      const match = release.assets?.find(
        (asset) =>
          typeof asset.name === "string" &&
          typeof asset.browser_download_url === "string" &&
          pattern.test(asset.name)
      );
      if (match?.browser_download_url) {
        downloads[key] = match.browser_download_url;
        break;
      }
    }
  }

  return {
    downloads,
    releasePage: ordered[0]?.html_url ?? RELEASES_PAGE,
  };
}

let cachedBuildFetch: Promise<ResolvedReleaseDownloads> | null = null;

function getGitHubToken(): string | undefined {
  const proc = (
    globalThis as {
      process?: { env?: Record<string, string | undefined> };
    }
  ).process;
  return proc?.env?.GITHUB_TOKEN;
}

async function fetchReleasesFromApi(): Promise<ResolvedReleaseDownloads> {
  const headers: Record<string, string> = {
    Accept: "application/vnd.github+json",
  };
  const token = getGitHubToken();
  if (token) {
    headers.Authorization = `Bearer ${token}`;
  }

  try {
    const response = await fetch(RELEASES_API_URL, { headers });
    if (!response.ok) {
      return {
        downloads: { ...DEFAULT_DOWNLOADS },
        releasePage: RELEASES_PAGE,
      };
    }
    const data: unknown = await response.json();
    if (!Array.isArray(data)) {
      return {
        downloads: { ...DEFAULT_DOWNLOADS },
        releasePage: RELEASES_PAGE,
      };
    }
    return resolveDownloadsFromReleases(data as GitHubRelease[]);
  } catch {
    return {
      downloads: { ...DEFAULT_DOWNLOADS },
      releasePage: RELEASES_PAGE,
    };
  }
}

export function fetchLatestDownloads(): Promise<ResolvedReleaseDownloads> {
  if (typeof window === "undefined") {
    cachedBuildFetch ??= fetchReleasesFromApi();
    return cachedBuildFetch;
  }
  return fetchReleasesFromApi();
}

export const LANGUAGES = [
  "English",
  "Português",
  "Español",
  "Français",
  "Italiano",
  "Русский",
  "中文",
  "日本語",
] as const;
