'use client'

import { Download } from 'lucide-react'
import { motion } from 'motion/react'
import { useRef } from 'react'
import { BrandMark } from '@/components/brand-mark'
import { GithubIcon } from '@/components/github-icon'
import { HeroFluid } from '@/components/hero-fluid'
import { useInstallModal } from '@/lib/install-modal-store'
import { REPO_URL } from '@/lib/site'

const fadeUp = {
  hidden: { opacity: 0, y: 16 },
  visible: { opacity: 1, y: 0 },
}

const tags = ['Open source · AGPLv3', 'Zero telemetry', 'GNOME-native Flatpak']

export function Hero() {
  const openInstallModal = useInstallModal((state) => state.open)
  const sectionRef = useRef<HTMLElement>(null)

  return (
    <section ref={sectionRef} className="relative isolate overflow-hidden">
      <HeroFluid pointerTarget={sectionRef} className="absolute inset-0 -z-10" />
      <motion.div
        className="mx-auto max-w-[1100px] px-6 py-20 text-center sm:py-16"
        initial="hidden"
        whileInView="visible"
        viewport={{ once: true }}
        transition={{ duration: 0.35, ease: 'easeOut' }}
        variants={fadeUp}
      >
        <BrandMark className="motion-preset-focus mx-auto mb-6 h-10 w-14 text-white sm:h-14 sm:w-14" />

        <h1
          className="fl-text-4xl/6xl mx-auto text-balance font-heading text-foreground leading-[1.15]"
          style={{ marginBottom: 18, color: '#fff' }}
        >
          A comic reader built for the Linux desktop
        </h1>

        <p className="fl-text-base/lg mx-auto mt-6 max-w-[640px] text-pretty text-foreground/80 leading-relaxed">
          Pelta is a lightweight, GTK-native comic reader with sharp image upscaling, drag-and-drop
          .cbr and .cbz support, and no library to build. Fast to open, effortless to read, and
          private by default.
        </p>

        <div className="mt-8 flex flex-wrap items-center justify-center gap-4">
          <motion.button
            type="button"
            onClick={openInstallModal}
            transition={{ duration: 0.2, ease: 'easeOut' }}
            className="fl-text-sm/base inline-flex items-center gap-2 rounded-full bg-accent px-6 py-3 font-semibold text-accent-foreground shadow-sm hover:bg-yellow-300 hover:shadow-lg dark:bg-[#ff5216] dark:text-white dark:hover:bg-yellow-300 dark:hover:text-accent-foreground"
          >
            <Download className="h-4 w-4" aria-hidden="true" />
            Download
          </motion.button>

          <a
            href={REPO_URL}
            target="_blank"
            rel="noreferrer"
            className="fl-text-sm/base inline-flex items-center gap-2 rounded-full border border-foreground/35 bg-transparent px-6 py-3 font-semibold text-foreground transition-colors duration-200 ease-out hover:bg-foreground/10"
          >
            <GithubIcon className="h-4 w-4" />
            View on GitHub
          </a>
        </div>

        <ul className="fl-text-sm/base mt-8 flex flex-wrap items-center justify-center gap-x-6 gap-y-2 text-foreground/90">
          {tags.map((tag) => (
            <li key={tag} className="flex items-center gap-2">
              <span className="h-1.5 w-1.5 rounded-full bg-yellow-300" aria-hidden="true" />
              {tag}
            </li>
          ))}
        </ul>
      </motion.div>
    </section>
  )
}
