export type LinuxAsset = 'linux-x86_64' | 'linux-aarch64'
export type DesktopAsset = 'macos-arm64' | 'macos-x64' | 'windows-x64'
export type AssetKey = LinuxAsset | DesktopAsset

export type Downloads = {
  linuxVersion: string | null
  linuxReleaseUrl: string
  desktopVersion: string
  assets: Partial<Record<AssetKey, string>>
}

// macOS and Windows builds are hosted with the site in public/download/<version>/.
// To ship a new version, add the three installers and SHA256SUMS.txt there and bump this.
export const DESKTOP_VERSION = 'v0.1.7'

export const DESKTOP_ASSETS: Record<DesktopAsset, string> = {
  'macos-arm64': `/download/${DESKTOP_VERSION}/pelta-macos-arm64.dmg`,
  'macos-x64': `/download/${DESKTOP_VERSION}/pelta-macos-x64.dmg`,
  'windows-x64': `/download/${DESKTOP_VERSION}/pelta-windows-x64.msi`,
}

export const DESKTOP_CHECKSUMS = `/download/${DESKTOP_VERSION}/SHA256SUMS.txt`

export function isDesktopAsset(key: AssetKey): key is DesktopAsset {
  return key in DESKTOP_ASSETS
}

// Public, version-less names served by app/download/[file]. install.sh depends on them.
export const DOWNLOAD_FILES: Record<AssetKey, string> = {
  'macos-arm64': 'pelta-macos-arm64.dmg',
  'macos-x64': 'pelta-macos-x64.dmg',
  'windows-x64': 'pelta-windows-x64.msi',
  'linux-x86_64': 'pelta-linux-x86_64.flatpak',
  'linux-aarch64': 'pelta-linux-aarch64.flatpak',
}

// Links shared before the current download setup.
export const LEGACY_DOWNLOAD_FILES: Record<string, AssetKey> = {
  'peltacbr_0.2.dmg': 'macos-x64',
  'peltacbr_0.2.msi': 'windows-x64',
  'peltacbr_0.2.flatpak': 'linux-x86_64',
}
