'use client'

import { motion } from 'motion/react'
import { GithubIcon } from '@/components/github-icon'
import { REPO_URL } from '@/lib/site'

const LICENSE = 'GNU AGPLv3'

const fadeUp = {
  hidden: { opacity: 0, y: 16 },
  visible: { opacity: 1, y: 0 },
}

const values = [
  {
    lead: 'Pelta CBR is committed to free and open source software.',
    body: `It will never be for sale, and it stays that way through our ${LICENSE} license.`,
  },
  {
    lead: 'Built by humans, for humans.',
    body: 'This project is community-driven. Our aim is to improve the lives of users and the Linux desktop as a whole.',
  },
  {
    lead: 'We are committed to GNOME-first development.',
    body: 'Pelta CBR was conceived for GNOME and tracks the latest GNOME release. It will remain the desktop we target first, even as the Tauri build brings it to other platforms.',
  },
  {
    lead: 'Aesthetics matter as much as features.',
    body: 'Reading comics on the Linux desktop should be visually pleasing and enjoyable, built on consistent, familiar design patterns. New users should be able to open a comic without ever reaching for documentation.',
  },
  {
    lead: 'No accounts. No tracking. No noise.',
    body: 'Every feature has to earn its place by making reading better.',
  },
]

export function Manifesto() {
  return (
    <section
      id="manifesto"
      className="bg-white text-neutral-900 dark:bg-zinc-950 dark:text-zinc-50"
    >
      <div className="mx-auto max-w-[1100px] px-8 py-24 sm:py-32">
        <motion.div
          initial="hidden"
          whileInView="visible"
          viewport={{ once: true }}
          transition={{ duration: 0.35, ease: 'easeOut' }}
          variants={fadeUp}
          className="text-center"
        >
          <GithubIcon className="mx-auto h-14 w-14 text-neutral-900 dark:text-white" />
          <h2
            className="mt-6 text-balance font-bold font-heading"
            style={{ fontSize: 'clamp(1.8rem, 4vw, 2.6rem)' }}
          >
            Free &amp; open source, forever
          </h2>
          <p className="mt-4 text-lg text-neutral-600 dark:text-zinc-400">
            Pelta CBR is released under the {LICENSE}.
          </p>
          <a
            href={REPO_URL}
            target="_blank"
            rel="noreferrer"
            className="mt-8 inline-flex items-center gap-2 rounded-full bg-neutral-900 px-6 py-3 font-semibold text-sm text-white shadow-sm transition-colors hover:bg-neutral-700 dark:bg-white dark:text-neutral-900 dark:hover:bg-zinc-200"
          >
            <GithubIcon className="h-4 w-4" />
            View on GitHub
          </a>
        </motion.div>

        <motion.div
          initial="hidden"
          whileInView="visible"
          viewport={{ once: true }}
          transition={{ duration: 0.4, ease: 'easeOut', delay: 0.1 }}
          variants={fadeUp}
          className="mx-auto mt-16 max-w-[880px] rounded-3xl bg-zinc-800 p-8 text-white sm:p-12 dark:bg-[#C84B31] dark:ring-1 dark:ring-white/10"
        >
          <h3 className="font-bold font-heading text-3xl">The Pelta Manifesto</h3>

          <p className="mt-4 text-lg text-white/90 leading-8">
            The project has the following foundational values that guide its development:
          </p>

          <ol className="mt-8 space-y-6">
            {values.map((value, index) => (
              <li key={value.lead} className="grid grid-cols-[2.5rem_1fr] items-start gap-x-3">
                <span
                  className="flex h-8 w-8 items-center justify-center rounded-full bg-white font-bold text-black text-sm"
                  aria-hidden="true"
                >
                  {index + 1}
                </span>
                <p className="text-pretty text-lg text-white/90 leading-8">
                  <strong className="font-semibold text-white">{value.lead}</strong> {value.body}
                </p>
              </li>
            ))}
          </ol>

          <p className="mt-10 text-pretty border-white/25 border-t pt-6 text-base text-white/85 leading-7">
            These principles are heavily inspired by{' '}
            <a
              href="https://hylki.hyprlab.co/"
              target="_blank"
              rel="noreferrer"
              className="font-semibold text-white underline underline-offset-4 hover:decoration-2"
            >
              The Hylki Manifesto
            </a>{' '}
            and{' '}
            <a
              href="https://mindfuldesign.xyz/products/"
              target="_blank"
              rel="noreferrer"
              className="font-semibold text-white underline underline-offset-4 hover:decoration-2"
            >
              Calm Products for a Chaotic World
            </a>{' '}
            by Scott Riley.
          </p>
        </motion.div>
      </div>
    </section>
  )
}
