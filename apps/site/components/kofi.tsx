'use client'

import { motion } from 'motion/react'
import { MagazineCoverCard } from '@/components/text/magazine-cover-card'

const KOFI_URL = 'https://ko-fi.com/leonardobetti'
const fadeUp = {
  hidden: { opacity: 0, y: 16 },
  visible: { opacity: 1, y: 0 },
}

export function KoFi() {
  return (
    <section id="support" className="bg-white text-neutral-900 dark:bg-zinc-950 dark:text-zinc-50">
      <div className="mx-auto max-w-[1100px] px-8 pb-24 sm:pb-32">
        <hr className="mx-auto mb-16 max-w-[880px] border-neutral-200 sm:mb-20 dark:border-white/10" />
        <div className="mx-auto flex max-w-[880px] flex-col gap-10 md:flex-row md:items-center md:justify-between">
          <motion.div
            initial="hidden"
            whileInView="visible"
            viewport={{ once: true }}
            transition={{ duration: 0.35, ease: 'easeOut' }}
            variants={fadeUp}
            className="md:flex-1"
          >
            <h2 className="fl-text-xl/[2.6rem] text-balance font-bold font-heading">Whoami</h2>
            <p className="fl-text-lg/xl mt-2 max-w-[520px] text-balance text-left text-neutral-600 leading-8 dark:text-zinc-400">
              I am{' '}
              <a
                href="https://leonardobetti.co.uk/"
                target="_blank"
                rel="noreferrer"
                className="font-semibold text-neutral-900 hover:decoration-2 dark:text-white"
              >
                Leonardo Betti
              </a>
              , a product designer living in London, UK. Pelta CBR is a hobby project I build in my
              spare time. If it is useful, you are welcome to support it on Ko-fi. Donations help
              fund an iOS release that isn’t ready yet.
            </p>
          </motion.div>

          <motion.div
            initial="hidden"
            whileInView="visible"
            viewport={{ once: true }}
            transition={{ duration: 0.35, ease: 'easeOut', delay: 0.1 }}
            variants={fadeUp}
            className="w-full shrink-0 md:w-auto"
          >
            <MagazineCoverCard
              className="aspect-square h-auto w-full md:h-72 md:w-72"
              href={KOFI_URL}
              target="_blank"
              rel="noreferrer"
              badge="Ko-fi"
              title="Buy me a"
              subtitle="coffee"
              image="/coffee1.jpg"
              imageAlt="Milk being poured into a cup of latte held in a hand"
            />
          </motion.div>
        </div>
      </div>
    </section>
  )
}
