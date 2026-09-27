'use client'

import { GithubIcon } from '@/components/github-icon'
import { ThemeToggle } from '@/components/theme-toggle'
import { useInstallModal } from '@/lib/install-modal-store'
import { REPO_URL } from '@/lib/site'

export function Header() {
  const openInstallModal = useInstallModal((state) => state.open)

  return (
    <header className="sticky top-0 z-50 bg-background">
      <div className="mx-auto mt-6 flex h-16 max-w-[1100px] items-center justify-between px-6">
        <a
          href="/"
          className="motion-preset-focus fl-text-xl/2xl font-black font-heading text-white tracking-tight"
        >
          Pelta CBR
        </a>

        <div className="flex items-center gap-3">
          <a
            href={REPO_URL}
            target="_blank"
            rel="noreferrer"
            aria-label="View source on GitHub"
            className="motion-preset-focus inline-flex h-9 w-9 items-center justify-center rounded-full border border-foreground/25 text-foreground transition-colors hover:bg-foreground/10"
          >
            <GithubIcon className="h-4 w-4" />
          </a>

          <ThemeToggle />

          <button
            type="button"
            onClick={openInstallModal}
            className="motion-preset-shake fl-text-sm/base inline-flex items-center rounded-full bg-accent px-5 py-2 font-semibold text-accent-foreground shadow-sm transition-transform hover:bg-yellow-300 dark:bg-[#ff5216] dark:text-white dark:hover:bg-yellow-300 dark:hover:text-accent-foreground"
          >
            Get Pelta
          </button>
        </div>
      </div>
    </header>
  )
}
