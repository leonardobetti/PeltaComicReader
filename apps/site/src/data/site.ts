export const REPO_URL = "https://github.com/leonardobetti/PeltaComicReader";
export const KOFI_URL = "https://ko-fi.com/leonardobetti";
export const RELEASES_PAGE = `${REPO_URL}/releases/latest`;
const RELEASES_DOWNLOAD = `${REPO_URL}/releases/latest/download`;

export const DOWNLOADS = {
  linux: `${RELEASES_DOWNLOAD}/PeltaComicReader-linux-x86_64.AppImage`,
  macArm: `${RELEASES_DOWNLOAD}/PeltaComicReader-macos-arm64.dmg`,
  macIntel: `${RELEASES_DOWNLOAD}/PeltaComicReader-macos-x86_64.dmg`,
  windows: `${RELEASES_DOWNLOAD}/PeltaComicReader-windows-x86_64.msi`,
  android: `${RELEASES_DOWNLOAD}/PeltaComicReader-android-arm64.apk`,
} as const;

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
