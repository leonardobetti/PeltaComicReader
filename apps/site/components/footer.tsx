import { AiNoticeModal } from '@/components/ai-notice-modal'
import { BrandMark } from '@/components/brand-mark'
import { GithubIcon } from '@/components/github-icon'
import { REPO_URL } from '@/lib/site'

const links = [
  { label: 'Features', href: '#features' },
  { label: 'Manifesto', href: '#manifesto' },
]

export function Footer() {
  return (
    <footer className="bg-background text-foreground">
      <div className="mx-auto flex max-w-[1100px] flex-col gap-8 px-8 py-12 sm:flex-row sm:items-end sm:justify-between">
        <div>
          <a
            href="/"
            className="fl-text-lg/xl inline-flex items-center gap-2 font-black font-heading tracking-tight"
          >
            <BrandMark className="h-6 w-6" />
            Pelta CBR
          </a>
          <p className="fl-text-sm/base mt-2 text-foreground/75">
            © {new Date().getFullYear()} Pelta CBR · Free and open source under the GNU AGPLv3.
          </p>
        </div>

        <nav
          aria-label="Footer"
          className="fl-text-sm/base flex flex-wrap items-center gap-x-6 gap-y-3 font-semibold sm:items-end"
        >
          {links.map((link) => (
            <a
              key={link.label}
              href={link.href}
              className="text-foreground/85 transition-colors hover:text-foreground"
            >
              {link.label}
            </a>
          ))}
          <AiNoticeModal className="cursor-pointer text-foreground/85 transition-colors hover:text-foreground" />
          <a
            href={REPO_URL}
            target="_blank"
            rel="noreferrer"
            aria-label="View source on GitHub"
            className="inline-flex h-9 w-9 items-center justify-center rounded-full border border-foreground/25 transition-colors hover:bg-foreground/10"
          >
            <GithubIcon className="h-4 w-4" />
          </a>
        </nav>
      </div>
    </footer>
  )
}
