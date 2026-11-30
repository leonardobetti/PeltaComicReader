'use client'

import { motion } from 'motion/react'
import { GithubIcon } from '@/components/github-icon'
import { REPO_URL } from '@/lib/site'

const LICENSE = 'GNU AGPLv3'

const fadeUp = {
  hidden: { opacity: 0, y: 14 },
  visible: { opacity: 1, y: 0 },
}

const transition = { duration: 0.35, ease: [0.22, 1, 0.36, 1] as const }

const principles = [
  {
    id: 'open-source',
    title: 'Free & open source',
    body: `It will never be for sale, and it stays that way through our ${LICENSE} license.`,
  },
  {
    id: 'community',
    title: 'Built by humans',
    body: 'This project is community-driven. Our aim is to improve the lives of readers and the Linux desktop as a whole.',
  },
  {
    id: 'gnome-first',
    title: 'GNOME-first',
    body: 'Conceived for GNOME and tracking the latest release. It remains the desktop we target first, even as the Tauri build brings Pelta to other platforms.',
  },
]

export function Manifesto() {
  return (
    <section id="manifesto" className="bg-neutral-950 text-white dark:bg-zinc-900">
      <div className="mx-auto max-w-[1100px] px-8 py-24 sm:py-28">
        <motion.div
          initial="hidden"
          whileInView="visible"
          viewport={{ once: true }}
          transition={transition}
          variants={fadeUp}
          className="flex flex-col justify-between gap-6 border-white/12 border-b pb-10 sm:flex-row sm:items-end"
        >
          <div>
            <div className="mb-5 h-0.5 w-10 bg-[#ff5216]" aria-hidden="true" />
            <h2 className="fl-text-3xl/[2.6rem] text-balance font-bold font-heading text-white">
              Free &amp; open source, forever
            </h2>
            <p className="fl-text-base/lg mt-3 max-w-[52ch] text-zinc-400">
              Released under the {LICENSE}. Built to stay honest, legible, and independent.
            </p>
          </div>

          <a
            href={REPO_URL}
            target="_blank"
            rel="noreferrer"
            className="fl-text-sm/base inline-flex w-fit shrink-0 items-center gap-2 rounded-full bg-white px-5 py-2.5 font-semibold text-neutral-950 transition-colors duration-200 hover:bg-[#ff5216] hover:text-white"
          >
            <GithubIcon className="h-4 w-4" />
            View on GitHub
          </a>
        </motion.div>

        <ul className="group/list divide-y divide-white/10">
          {principles.map((principle, index) => (
            <motion.li
              key={principle.id}
              initial="hidden"
              whileInView="visible"
              viewport={{ once: true }}
              transition={{ ...transition, delay: index * 0.04 }}
              variants={fadeUp}
              className="grid gap-2 py-6 transition-opacity duration-200 hover:opacity-100! group-hover/list:opacity-45 sm:grid-cols-12 sm:items-baseline sm:gap-8 sm:py-7"
            >
              <div className="flex items-center gap-3 sm:col-span-4">
                <span
                  className="h-1.5 w-1.5 shrink-0 rounded-full bg-[#ff5216]"
                  aria-hidden="true"
                />
                <h3 className="fl-text-lg/xl font-bold font-heading text-white">
                  {principle.title}
                </h3>
              </div>
              <p className="fl-text-base/lg text-pretty text-zinc-300 leading-relaxed sm:col-span-8">
                {principle.body}
              </p>
            </motion.li>
          ))}
        </ul>
      </div>
    </section>
  )
}
