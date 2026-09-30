'use client'

import * as Dialog from '@radix-ui/react-dialog'
import {
  IconBrandApple,
  IconBrandWindows,
  IconBrowser,
  IconPackage,
  IconTerminal2,
} from '@tabler/icons-react'
import { Check, ChevronRight, Copy, Download, ExternalLink, X } from 'lucide-react'
import { AnimatePresence, motion } from 'motion/react'
import { useEffect, useId, useRef, useState } from 'react'
import { BrandMark } from '@/components/brand-mark'
import { type AssetKey, DESKTOP_CHECKSUMS, DOWNLOAD_FILES, type Downloads } from '@/lib/downloads'
import { useInstallModal } from '@/lib/install-modal-store'
import { DOWNLOAD_URL, INSTALL_SCRIPT_URL, RELEASES_URL, WEB_APP_URL } from '@/lib/site'
import { cn } from '@/lib/utils'

type Platform = 'linux' | 'macos' | 'windows' | 'browser'
type DesktopPlatform = Exclude<Platform, 'browser'>
type Arch = 'arm64' | 'x64'

const platforms: {
  id: Platform
  label: string
  subtitle: string
  icon: typeof IconBrowser
}[] = [
  { id: 'linux', label: 'Linux', subtitle: 'Fedora, SteamOS, Arch & more', icon: IconTerminal2 },
  { id: 'macos', label: 'macOS', subtitle: 'Apple silicon & Intel', icon: IconBrandApple },
  { id: 'windows', label: 'Windows', subtitle: 'Windows 10 & 11', icon: IconBrandWindows },
  { id: 'browser', label: 'Browser', subtitle: 'No install needed', icon: IconBrowser },
]

const installScriptCommand = `curl -fsSL ${INSTALL_SCRIPT_URL} | bash`

const installs: Record<
  DesktopPlatform,
  {
    extension: string
    helper: string
    note?: string
    command: string
    commandNote: string
    archs?: { id: Arch; label: string; short: string }[]
    option?: { label: string; description: string }
  }
> = {
  linux: {
    extension: '.flatpak',
    archs: [
      { id: 'x64', label: 'x86_64 (most PCs, Steam Deck)', short: 'x86_64' },
      { id: 'arm64', label: 'ARM64', short: 'ARM64' },
    ],
    option: {
      label: 'Full Flatpak download',
      description: 'A complete Flatpak bundle, works on any distro with Flatpak support.',
    },
    helper:
      'Open the downloaded file and your app store (GNOME Software, KDE Discover, or similar) installs Pelta CBR and keeps it updated.',
    command: installScriptCommand,
    commandNote:
      'Checks Flatpak and Flathub, picks the right build for your processor, and installs it.',
  },
  macos: {
    extension: '.dmg',
    archs: [
      { id: 'arm64', label: 'Apple silicon (M1 and newer)', short: 'Apple silicon' },
      { id: 'x64', label: 'Intel', short: 'Intel' },
    ],
    helper: 'Open the downloaded .dmg and drag Pelta CBR into Applications.',
    note: 'Pelta CBR is not notarized by Apple yet. The first time you open it, macOS says it can’t verify the app. Close that message, then within an hour open System Settings › Privacy & Security and click Open Anyway. macOS remembers your choice.',
    command: installScriptCommand,
    commandNote: 'Picks the right build for your Mac and copies Pelta CBR into Applications.',
  },
  windows: {
    extension: '.msi',
    helper: 'Open the downloaded .msi and follow the installer.',
    command: String.raw`Invoke-WebRequest -UseBasicParsing -Uri "${DOWNLOAD_URL}/${DOWNLOAD_FILES['windows-x64']}" -OutFile "$env:USERPROFILE\Downloads\pelta-windows-x64.msi"; Start-Process "$env:USERPROFILE\Downloads\pelta-windows-x64.msi"`,
    commandNote: 'Run in PowerShell. Downloads the latest installer and opens it.',
  },
}

function assetKeyFor(platform: DesktopPlatform, arch: Arch): AssetKey {
  if (platform === 'windows') return 'windows-x64'
  if (platform === 'macos') return arch === 'arm64' ? 'macos-arm64' : 'macos-x64'
  return arch === 'arm64' ? 'linux-aarch64' : 'linux-x86_64'
}

const stepTransition = { duration: 0.2, ease: 'easeOut' } as const

const primaryButton =
  'flex w-full items-center justify-center gap-2 rounded-full bg-accent px-6 py-3.5 fl-text-base/lg font-semibold text-accent-foreground shadow-sm transition hover:bg-yellow-300 hover:shadow-lg'

const stepLabel = 'fl-text-xs/sm font-semibold uppercase tracking-wider text-foreground/75'

function detectPlatform(): Platform {
  if (typeof navigator === 'undefined') return 'linux'
  const ua = navigator.userAgent.toLowerCase()
  if (/android|iphone|ipad|ipod|cros/.test(ua)) return 'browser'
  if (ua.includes('mac')) return 'macos'
  if (ua.includes('win')) return 'windows'
  if (ua.includes('linux') || ua.includes('x11')) return 'linux'
  return 'browser'
}

function detectArch(): Arch {
  if (typeof navigator === 'undefined') return 'x64'
  const ua = navigator.userAgent.toLowerCase()
  if (/aarch64|arm64|armv8/.test(ua)) return 'arm64'
  // Every Mac browser reports "Intel Mac OS X"; Apple silicon is the safer default.
  if (ua.includes('mac')) return 'arm64'
  return 'x64'
}

type UserAgentData = {
  getHighEntropyValues(hints: string[]): Promise<{ architecture?: string }>
}

export function InstallModal({ downloads }: { downloads: Downloads }) {
  const isOpen = useInstallModal((state) => state.isOpen)
  const close = useInstallModal((state) => state.close)
  const [platform, setPlatform] = useState<Platform>(detectPlatform)
  const [arch, setArch] = useState<Arch>(detectArch)

  useEffect(() => {
    const uaData = (navigator as Navigator & { userAgentData?: UserAgentData }).userAgentData
    uaData
      ?.getHighEntropyValues(['architecture'])
      .then(({ architecture }) => {
        if (architecture === 'arm') setArch('arm64')
        else if (architecture === 'x86') setArch('x64')
      })
      .catch(() => {})
  }, [])

  return (
    <Dialog.Root open={isOpen} onOpenChange={(open) => !open && close()}>
      <AnimatePresence>
        {isOpen && (
          <Dialog.Portal forceMount>
            <Dialog.Overlay asChild forceMount>
              <motion.div
                className="fixed inset-0 z-[60] bg-black/50 backdrop-blur-sm"
                initial={{ opacity: 0 }}
                animate={{ opacity: 1 }}
                exit={{ opacity: 0 }}
                transition={stepTransition}
              />
            </Dialog.Overlay>

            <div className="pointer-events-none fixed inset-0 z-[60] flex items-center justify-center p-4">
              <Dialog.Content asChild forceMount>
                <motion.div
                  className="pointer-events-auto relative max-h-[calc(100dvh-2rem)] w-full max-w-2xl overflow-y-auto rounded-2xl bg-background p-6 text-foreground shadow-2xl shadow-black/30 sm:p-8"
                  initial={{ opacity: 0, scale: 0.96 }}
                  animate={{ opacity: 1, scale: 1 }}
                  exit={{ opacity: 0, scale: 0.96 }}
                  transition={stepTransition}
                >
                  <Dialog.Close
                    aria-label="Close"
                    className="absolute top-4 right-4 inline-flex h-9 w-9 items-center justify-center rounded-full text-foreground transition-colors hover:bg-foreground/10"
                  >
                    <X className="h-5 w-5" aria-hidden="true" />
                  </Dialog.Close>

                  <div className="flex items-center gap-3 pr-10">
                    <BrandMark className="h-9 w-9 text-white" />
                    <Dialog.Title className="fl-text-xl/2xl font-bold font-heading">
                      Install Pelta CBR
                    </Dialog.Title>
                  </div>
                  <Dialog.Description className="sr-only">
                    Pick your computer, then pick how to install.
                  </Dialog.Description>

                  <section className="mt-8">
                    <h3 className={stepLabel}>Your computer</h3>
                    <div className="mt-3 grid grid-cols-2 gap-3 sm:grid-cols-4">
                      {platforms.map((item) => {
                        const selected = item.id === platform
                        return (
                          <button
                            key={item.id}
                            type="button"
                            aria-pressed={selected}
                            onClick={() => setPlatform(item.id)}
                            className={cn(
                              'flex flex-col items-start gap-2 rounded-xl border p-4 text-left transition-colors',
                              selected
                                ? 'border-accent bg-accent/15'
                                : 'border-foreground/25 hover:border-foreground/50 hover:bg-foreground/5',
                            )}
                          >
                            <item.icon className="h-6 w-6" stroke={1.75} aria-hidden="true" />
                            <span className="font-semibold">{item.label}</span>
                            <span className="fl-text-xs/sm text-foreground/75 leading-snug">
                              {item.subtitle}
                            </span>
                          </button>
                        )
                      })}
                    </div>
                  </section>

                  <AnimatePresence mode="wait" initial={false}>
                    <motion.div
                      key={platform}
                      initial={{ opacity: 0, y: 8 }}
                      animate={{ opacity: 1, y: 0 }}
                      exit={{ opacity: 0, y: -8 }}
                      transition={stepTransition}
                      className="mt-8"
                    >
                      {platform === 'browser' ? (
                        <BrowserStep />
                      ) : (
                        <DesktopStep
                          platform={platform}
                          arch={arch}
                          onArchChange={setArch}
                          downloads={downloads}
                        />
                      )}
                    </motion.div>
                  </AnimatePresence>
                </motion.div>
              </Dialog.Content>
            </div>
          </Dialog.Portal>
        )}
      </AnimatePresence>
    </Dialog.Root>
  )
}

function DesktopStep({
  platform,
  arch,
  onArchChange,
  downloads,
}: {
  platform: DesktopPlatform
  arch: Arch
  onArchChange: (arch: Arch) => void
  downloads: Downloads
}) {
  const install = installs[platform]
  const isLinux = platform === 'linux'
  const version = isLinux ? downloads.linuxVersion : downloads.desktopVersion
  const assetUrl = downloads.assets[assetKeyFor(platform, arch)]
  const archLabel = install.archs?.find((option) => option.id === arch)?.short

  return (
    <section>
      <h3 className={stepLabel}>How to install</h3>

      {install.option && (
        <div className="mt-3 flex items-start gap-3 rounded-xl border border-accent bg-accent/15 p-4">
          <IconPackage className="mt-0.5 h-6 w-6 shrink-0" stroke={1.75} aria-hidden="true" />
          <div>
            <p className="font-semibold">{install.option.label}</p>
            <p className="fl-text-sm/base mt-0.5 text-foreground/80">
              {install.option.description}
            </p>
          </div>
        </div>
      )}

      {install.archs && (
        <fieldset className="mt-5">
          <legend className={stepLabel}>Processor</legend>
          <div className="mt-3 flex flex-wrap gap-2">
            {install.archs.map((option) => (
              <button
                key={option.id}
                type="button"
                aria-pressed={option.id === arch}
                onClick={() => onArchChange(option.id)}
                className={cn(
                  'fl-text-sm/base rounded-full border px-4 py-1.5 font-semibold transition-colors',
                  option.id === arch
                    ? 'border-accent bg-accent/15'
                    : 'border-foreground/25 hover:border-foreground/50 hover:bg-foreground/5',
                )}
              >
                {option.label}
              </button>
            ))}
          </div>
        </fieldset>
      )}

      {assetUrl && version ? (
        <>
          <a href={assetUrl} download={!isLinux} className={cn(primaryButton, 'mt-5')}>
            <Download className="h-5 w-5" aria-hidden="true" />
            Download {version} ({install.extension})
          </a>
          <p className="fl-text-sm/base mt-3 text-pretty text-center text-foreground/80">
            {install.helper}
          </p>
          {install.note && (
            <p className="fl-text-sm/base mt-3 text-pretty text-center text-foreground/80">
              {install.note}
            </p>
          )}
          {!isLinux && (
            <p className="fl-text-xs/sm mt-2 text-center text-foreground/75">
              <a
                href={DESKTOP_CHECKSUMS}
                className="font-semibold underline underline-offset-2 hover:text-foreground"
              >
                SHA-256 checksums
              </a>
            </p>
          )}
        </>
      ) : (
        <a
          href={downloads.linuxReleaseUrl}
          target="_blank"
          rel="noreferrer"
          className={cn(
            primaryButton,
            'mt-5 bg-foreground/10 text-foreground hover:bg-foreground/15',
          )}
        >
          {version
            ? `No ${archLabel ? `${archLabel} ` : ''}build in ${version} yet, see GitHub Releases`
            : 'Get the latest version on GitHub Releases'}
          <ExternalLink className="h-5 w-5" aria-hidden="true" />
        </a>
      )}

      <TerminalInstall command={install.command} note={install.commandNote} />

      {isLinux && (
        <p className="fl-text-xs/sm mt-8 text-pretty text-center text-foreground/75">
          Every option installs the same app. Older versions and the changelog are on{' '}
          <a
            href={RELEASES_URL}
            target="_blank"
            rel="noreferrer"
            className="font-semibold underline underline-offset-2 hover:text-foreground"
          >
            GitHub Releases
          </a>
          .
        </p>
      )}
    </section>
  )
}

function BrowserStep() {
  return (
    <section>
      <p className="text-pretty text-center text-foreground/90">
        No install needed. Pelta CBR runs directly in your browser.
      </p>
      <a href={WEB_APP_URL} target="_blank" rel="noreferrer" className={cn(primaryButton, 'mt-5')}>
        Open in Browser
        <ExternalLink className="h-5 w-5" aria-hidden="true" />
      </a>
    </section>
  )
}

function TerminalInstall({ command, note }: { command: string; note: string }) {
  const [open, setOpen] = useState(false)
  const panelId = useId()

  return (
    <div className="mt-6">
      <button
        type="button"
        aria-expanded={open}
        aria-controls={panelId}
        onClick={() => setOpen((value) => !value)}
        className="fl-text-sm/base inline-flex items-center gap-1.5 font-semibold text-foreground/90 transition-colors hover:text-foreground"
      >
        <ChevronRight
          className={cn('h-4 w-4 transition-transform duration-200', open && 'rotate-90')}
          aria-hidden="true"
        />
        Prefer the terminal?
      </button>

      <AnimatePresence initial={false}>
        {open && (
          <motion.div
            id={panelId}
            initial={{ height: 0, opacity: 0 }}
            animate={{ height: 'auto', opacity: 1 }}
            exit={{ height: 0, opacity: 0 }}
            transition={stepTransition}
            className="overflow-hidden"
          >
            <div className="mt-3 flex items-center gap-2 rounded-xl bg-zinc-950 py-2 pr-2 pl-4">
              <pre className="fl-text-[13px]/[14px] min-w-0 flex-1 overflow-x-auto py-2 font-mono text-zinc-100 leading-6">
                <code>{command}</code>
              </pre>
              <CopyButton text={command} />
            </div>
            <p className="fl-text-xs/sm mt-2 text-foreground/75">{note}</p>
          </motion.div>
        )}
      </AnimatePresence>
    </div>
  )
}

function CopyButton({ text }: { text: string }) {
  const [copied, setCopied] = useState(false)
  const timeout = useRef<ReturnType<typeof setTimeout>>(undefined)

  useEffect(() => () => clearTimeout(timeout.current), [])

  async function copy() {
    try {
      await navigator.clipboard.writeText(text)
    } catch {
      return
    }
    setCopied(true)
    clearTimeout(timeout.current)
    timeout.current = setTimeout(() => setCopied(false), 1500)
  }

  return (
    <button
      type="button"
      onClick={copy}
      className="fl-text-xs/sm inline-flex shrink-0 items-center gap-1.5 rounded-lg px-3 py-2 font-semibold text-zinc-300 transition-colors hover:bg-white/10 hover:text-white"
    >
      {copied ? (
        <Check className="h-4 w-4" aria-hidden="true" />
      ) : (
        <Copy className="h-4 w-4" aria-hidden="true" />
      )}
      <span aria-live="polite">{copied ? 'Copied' : 'Copy'}</span>
    </button>
  )
}
