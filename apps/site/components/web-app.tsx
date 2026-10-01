'use client'

import { ArrowUpRightIcon, type ArrowUpRightIconHandle } from '@animateicons/react/lucide'
import { motion } from 'motion/react'
import Image from 'next/image'
import { useRef } from 'react'
import { LaptopMockupCard } from '@/components/mockups/laptop-mockup-card'

const WEB_APP_URL = 'https://pelta-comic-web.vercel.app/'
const fadeUp = {
  hidden: { opacity: 0, y: 16 },
  visible: { opacity: 1, y: 0 },
}

export function WebApp() {
  const arrowRef = useRef<ArrowUpRightIconHandle>(null)

  return (
    <section id="web" className="bg-white text-neutral-900 dark:bg-zinc-950 dark:text-zinc-50">
      <div className="mx-auto max-w-[1100px] px-8 pb-24 sm:pb-32">
        <div className="flex flex-col gap-10 md:flex-row md:items-center md:justify-between">
          <motion.div
            initial="hidden"
            whileInView="visible"
            viewport={{ once: true }}
            transition={{ duration: 0.35, ease: 'easeOut' }}
            variants={fadeUp}
            className="sm:pl-13 md:flex-1"
          >
            <h2 className="fl-text-2xl/[2.6rem] text-balance font-bold font-heading">
              Open in your browser
            </h2>
            <p className="fl-text-lg/xl mt-2 max-w-[520px] text-left text-neutral-600 leading-8 dark:text-zinc-400">
              Pelta CBR also runs in the browser. Drop in a .cbr or .cbz file and start reading.
            </p>
            <p className="fl-text-lg/xl mt-4 max-w-[520px] text-left text-neutral-600 leading-8 dark:text-zinc-400">
              The webapp decompresses the images into a cache on your device, and your files stay
              there.
            </p>
            <a
              href={WEB_APP_URL}
              target="_blank"
              rel="noreferrer"
              onMouseEnter={() => arrowRef.current?.startAnimation()}
              onMouseLeave={() => arrowRef.current?.stopAnimation()}
              className="fl-text-lg/xl mt-4 inline-flex items-center gap-1 font-semibold text-neutral-900 leading-8 hover:decoration-2 dark:text-white"
            >
              Open the page
              <ArrowUpRightIcon
                ref={arrowRef}
                size={20}
                duration={1}
                className="text-rose-700 dark:text-amber-300"
                aria-hidden="true"
              />
            </a>
          </motion.div>

          <motion.a
            href={WEB_APP_URL}
            target="_blank"
            rel="noreferrer"
            aria-label="Open Pelta in your browser"
            initial="hidden"
            whileInView="visible"
            viewport={{ once: true }}
            transition={{ duration: 0.35, ease: 'easeOut', delay: 0.1 }}
            variants={fadeUp}
            className="shrink-0 self-center"
          >
            <LaptopMockupCard variant="titanium">
              <Image
                src="/pelta-web.jpg"
                alt="The Pelta web app, ready for a .cbr, .cbz or .pdf file to be dropped in"
                fill
                sizes="(min-width: 768px) 372px, 268px"
                className="object-cover object-top"
              />
            </LaptopMockupCard>
          </motion.a>
        </div>
      </div>
    </section>
  )
}
