import { DESKTOP_ASSETS, DESKTOP_VERSION, type Downloads, type LinuxAsset } from '@/lib/downloads'
import { RELEASES_URL, REPO_SLUG } from '@/lib/site'

type GitHubRelease = {
  tag_name: string
  html_url: string
  draft: boolean
  prerelease: boolean
  assets: { name: string; browser_download_url: string }[]
}

type LinuxRelease = {
  version: string
  url: string
  assets: Partial<Record<LinuxAsset, string>>
}

// Bundle names come from the pelta-cbr-linux Flatpak workflow.
const linuxAssetPatterns: Record<LinuxAsset, RegExp> = {
  'linux-x86_64': /x86_64\.flatpak$/i,
  'linux-aarch64': /aarch64\.flatpak$/i,
}

// ISR cache for the GitHub releases lookup. Vercel's Data Cache survives redeploys;
// bump CACHE_BUST after publishing a Linux release if /download still points at the old tag.
const REVALIDATE_SECONDS = 60 * 60
const CACHE_BUST = 'v0.1.9'

export async function getLatestLinuxRelease(): Promise<LinuxRelease | null> {
  const headers: HeadersInit = {
    Accept: 'application/vnd.github+json',
    // Included so Next.js treats this as a new fetch cache entry.
    'X-Pelta-Release-Cache': CACHE_BUST,
  }
  if (process.env.GITHUB_TOKEN) headers.Authorization = `Bearer ${process.env.GITHUB_TOKEN}`

  let releases: GitHubRelease[]
  try {
    const res = await fetch(`https://api.github.com/repos/${REPO_SLUG}/releases?per_page=20`, {
      headers,
      next: { revalidate: REVALIDATE_SECONDS },
    })
    if (!res.ok) return null
    releases = await res.json()
  } catch {
    return null
  }

  // Stable releases win; while everything is still a pre-release, use the newest tagged one.
  const tagged = releases.filter((r) => !r.draft && /^v\d/.test(r.tag_name))
  const release = tagged.find((r) => !r.prerelease) ?? tagged[0]
  if (!release) return null

  const assets: LinuxRelease['assets'] = {}
  for (const key of Object.keys(linuxAssetPatterns) as LinuxAsset[]) {
    const asset = release.assets.find((a) => linuxAssetPatterns[key].test(a.name))
    if (asset) assets[key] = asset.browser_download_url
  }

  return { version: release.tag_name, url: release.html_url, assets }
}

export async function getDownloads(): Promise<Downloads> {
  const linux = await getLatestLinuxRelease()
  return {
    linuxVersion: linux?.version ?? null,
    linuxReleaseUrl: linux?.url ?? RELEASES_URL,
    desktopVersion: DESKTOP_VERSION,
    assets: { ...linux?.assets, ...DESKTOP_ASSETS },
  }
}
