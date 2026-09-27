'use client'

import { motion } from 'motion/react'
import Image from 'next/image'

const fadeUp = {
  hidden: { opacity: 0, y: 24 },
  visible: { opacity: 1, y: 0 },
}

export function DeviceMockup() {
  return (
    <>
      <div className="relative">
        {/* Matches the Features background so the mockup straddles both sections */}
        <div
          className="absolute inset-x-0 bottom-0 h-1/5 bg-white dark:bg-zinc-950"
          aria-hidden="true"
        />
        <motion.div
          initial="hidden"
          whileInView="visible"
          viewport={{ once: true }}
          transition={{ duration: 0.4, ease: 'easeOut', delay: 0.15 }}
          variants={fadeUp}
          className="relative mx-auto w-full max-w-[1100px] px-6"
        >
          <div className="mx-auto aspect-[16/10] w-full max-w-[960px] rounded-3xl border-8 border-device-frame bg-device-frame p-2 shadow-2xl shadow-black/20">
            <div className="relative h-full w-full overflow-hidden rounded-2xl bg-black">
              <Image
                src="/demo_cbr.jpg"
                alt="A comic spread open in Pelta CBR"
                fill
                preload
                sizes="(min-width: 1024px) 944px, 100vw"
                className="object-contain"
              />
            </div>
          </div>
        </motion.div>
      </div>

      <p className="fl-text-xs/sm bg-white px-6 pt-4 text-center text-neutral-500 dark:bg-zinc-950 dark:text-zinc-400">
        <a
          href="https://www.sssscomic.com/"
          target="_blank"
          rel="noreferrer"
          className="italic underline underline-offset-2 hover:text-neutral-900 dark:hover:text-white"
        >
          Stand Still. Stay Silent
        </a>{' '}
        by Minna Sundberg, licensed under{' '}
        <a
          href="https://creativecommons.org/licenses/by-nc/4.0/"
          target="_blank"
          rel="noreferrer"
          className="underline underline-offset-2 hover:text-neutral-900 dark:hover:text-white"
        >
          CC BY-NC
        </a>
        .
      </p>
    </>
  )
}
