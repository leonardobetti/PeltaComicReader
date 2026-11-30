'use client'

import { ArrowUpRight } from 'lucide-react'
import { motion } from 'motion/react'
import Image from 'next/image'
import { WEB_APP_URL } from '@/lib/site'

const fadeUp = {
  hidden: { opacity: 0, y: 14 },
  visible: { opacity: 1, y: 0 },
}

const transition = { duration: 0.35, ease: [0.22, 1, 0.36, 1] as const }

export function WebApp() {
  return (
    <section id="web" className="bg-white text-neutral-900 dark:bg-zinc-950 dark:text-zinc-50">
      <div className="mx-auto max-w-[1100px] px-8 pb-24 sm:pb-32">
        <hr className="mb-16 border-neutral-200 sm:mb-20 sm:ml-13 dark:border-white/10" />

        <div className="grid items-center gap-12 sm:pl-13 md:grid-cols-12 md:gap-10">
          <motion.div
            initial="hidden"
            whileInView="visible"
            viewport={{ once: true }}
            transition={transition}
            variants={fadeUp}
            className="md:col-span-5"
          >
            <h2 className="fl-text-2xl/[2.6rem] text-balance font-bold font-heading">
              Open in your browser
            </h2>
            <p className="fl-text-base/lg mt-4 max-w-[44ch] text-pretty text-neutral-600 leading-relaxed dark:text-zinc-400">
              No install needed when you just want to read. Drop a .cbr, .cbz, or .pdf into the web
              reader and flip straight in.
            </p>
            <p className="fl-text-base/lg mt-3 max-w-[44ch] text-pretty text-neutral-600 leading-relaxed dark:text-zinc-400">
              Archives unpack into a local cache on your device. Nothing is uploaded, and your files
              never leave the browser.
            </p>

            <a
              href={WEB_APP_URL}
              target="_blank"
              rel="noreferrer"
              className="group fl-text-base/lg mt-7 inline-flex items-center gap-1.5 font-semibold text-neutral-900 transition-colors duration-200 hover:text-[#ff5216] dark:text-white dark:hover:text-[#ff5216]"
            >
              <span>Open web reader</span>
              <ArrowUpRight
                className="h-4.5 w-4.5 text-[#ff5216] transition-transform duration-200 group-hover:translate-x-0.5 group-hover:-translate-y-0.5"
                aria-hidden="true"
              />
            </a>
          </motion.div>

          <motion.a
            href={WEB_APP_URL}
            target="_blank"
            rel="noreferrer"
            aria-label="Open Pelta CBR in your browser"
            initial="hidden"
            whileInView="visible"
            viewport={{ once: true }}
            transition={{ ...transition, delay: 0.08 }}
            variants={fadeUp}
            className="group block md:col-span-7"
          >
            <div className="overflow-hidden rounded-2xl border border-neutral-200 bg-neutral-50 shadow-[0_1px_2px_rgba(0,0,0,0.04),0_12px_32px_rgba(0,0,0,0.06)] transition-transform duration-300 ease-out group-hover:-translate-y-1 dark:border-white/10 dark:bg-zinc-900 dark:shadow-[0_16px_40px_rgba(0,0,0,0.45)]">
              <div className="flex items-center justify-between border-neutral-200/80 border-b px-4 py-2.5 dark:border-white/10">
                <div className="flex items-center gap-1.5" aria-hidden="true">
                  <span className="h-2.5 w-2.5 rounded-full bg-neutral-300 dark:bg-zinc-700" />
                  <span className="h-2.5 w-2.5 rounded-full bg-neutral-300 dark:bg-zinc-700" />
                  <span className="h-2.5 w-2.5 rounded-full bg-neutral-300 dark:bg-zinc-700" />
                </div>
                <span className="text-neutral-500 text-xs tabular-nums dark:text-zinc-400">
                  pelta-comic-web.vercel.app
                </span>
                <ArrowUpRight
                  className="h-3.5 w-3.5 text-neutral-400 transition-colors duration-200 group-hover:text-[#ff5216] dark:text-zinc-500"
                  aria-hidden="true"
                />
              </div>
              <div className="relative aspect-[16/10] w-full bg-white">
                <Image
                  src="/pelta-web.jpg"
                  alt="The Pelta web app, ready for a .cbr, .cbz or .pdf file to be dropped in"
                  fill
                  sizes="(min-width: 768px) 580px, 100vw"
                  className="object-cover object-center transition-transform duration-500 ease-out group-hover:scale-[1.015]"
                />
              </div>
            </div>
          </motion.a>
        </div>
      </div>
    </section>
  )
}
