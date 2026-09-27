import {
  type AssetKey,
  DESKTOP_ASSETS,
  DOWNLOAD_FILES,
  isDesktopAsset,
  LEGACY_DOWNLOAD_FILES,
} from '@/lib/downloads'
import { getLatestLinuxRelease } from '@/lib/releases'

const keyByFile: Record<string, AssetKey> = {
  ...LEGACY_DOWNLOAD_FILES,
  ...Object.fromEntries(
    (Object.entries(DOWNLOAD_FILES) as [AssetKey, string][]).map(([key, file]) => [file, key]),
  ),
}

export async function GET(request: Request, { params }: { params: Promise<{ file: string }> }) {
  const { file } = await params
  const key = keyByFile[file]
  if (!key) return new Response('Unknown download.\n', { status: 404 })

  if (isDesktopAsset(key)) {
    return Response.redirect(new URL(DESKTOP_ASSETS[key], request.url), 302)
  }

  const release = await getLatestLinuxRelease()
  if (!release) return new Response('Could not reach GitHub Releases.\n', { status: 503 })

  const url = release.assets[key]
  if (!url) {
    return new Response(`Release ${release.version} has no ${key} build.\n`, { status: 404 })
  }
  return Response.redirect(url, 302)
}
